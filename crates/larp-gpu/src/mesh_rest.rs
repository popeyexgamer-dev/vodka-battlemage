//! A mesh pipeline is never left bound behind its own draws on an Intel
//! card. The Arc B580 hung or faulted at a small driver address whenever a
//! mesh pipeline stayed bound on a list while copies, clears, dispatches,
//! barriers or `Close()` were recorded after it.
//!
//! So a list that has a mesh pipeline bound gets a plain vertex pipeline (the
//! rest pipeline) before anything else is recorded into it
//! (`HostList::leave_mesh`): before every title call that records, before a
//! draw, dispatch or indirect execution binds a pipeline of another kind, and
//! before the list closes. Inside `State::bind` for a mesh draw, card buffer
//! copies run full `HostList::leave_mesh()`, and the end of `State::bind`
//! restores the active root signature and root arguments before rebinding the
//! mesh PSO.
//!
//! `LARP_MESH_REST`: `off` (never), `bind` (bind the rest pipeline), `draw`
//! (bind it and draw one point it clips away). Default: `bind` on an Intel
//! card, `off` on others.
//! `LARP_MESH_REST_DIRECT=1`: leave the mesh pipeline right after every mesh
//! draw or indirect mesh dispatch.
//! `LARP_MESH_FENCE=1`: emit a UAV barrier right after every mesh draw or
//! indirect mesh dispatch.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{D3D_PRIMITIVE_TOPOLOGY_POINTLIST, ID3DBlob};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::core::s;

/// Since the last report line: mesh pipelines bound on host lists, rest
/// pipelines bound, and rest draws ([`line`]).
static COUNTS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
static FRAMES: AtomicU64 = AtomicU64::new(0);

/// A mesh pipeline was bound on a host list.
pub(crate) fn note_mesh_bind() {
    COUNTS[0].fetch_add(1, Ordering::Relaxed);
}

/// Adds presented frames to the window reported by [`line`].
pub(crate) fn note_frames(frames: u64) {
    FRAMES.fetch_add(frames, Ordering::Relaxed);
}

/// Logs the per-frame mesh and rest pipeline bind counts since the last call.
pub(crate) fn line() {
    let frames = FRAMES.swap(0, Ordering::Relaxed) as f64;
    if frames <= 0.0 {
        return;
    }
    let [mesh, rests, draws] = [0, 1, 2].map(|i| COUNTS[i].swap(0, Ordering::Relaxed) as f64 / frames);
    if mesh + rests > 0.0 {
        tracing::info!(
            "mesh pipelines per frame (LARP_MESH_REST={:?}): {mesh:.1} bound, {rests:.1} rest pipelines bound in their place before other work ({draws:.1} with a draw)",
            mode()
        );
    }
}

/// What [`record`] does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    Off,
    Bind,
    Draw,
}

fn env_flag(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| {
        matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
    })
}

/// [`Mode`], from `LARP_MESH_REST` or the host GPU vendor.
pub(crate) fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| {
        let mode = match std::env::var("LARP_MESH_REST")
            .ok()
            .map(|v| v.trim().to_ascii_lowercase())
            .as_deref()
        {
            Some("off" | "0" | "false" | "no") => Mode::Off,
            Some("bind" | "1" | "on" | "true" | "yes") => Mode::Bind,
            Some("draw" | "2") => Mode::Draw,
            _ if larp_shader::emit::host_is_intel() => Mode::Bind,
            _ => Mode::Off,
        };
        if mode != Mode::Off {
            tracing::info!(?mode, "mesh pipelines are unbound before other work (LARP_MESH_REST)");
        }
        mode
    })
}

/// Whether every mesh draw/indirect mesh dispatch is immediately followed by
/// `leave_mesh()`.
pub(crate) fn direct() -> bool {
    static DIRECT: OnceLock<bool> = OnceLock::new();
    *DIRECT.get_or_init(|| env_flag("LARP_MESH_REST_DIRECT"))
}

/// Whether every mesh draw/indirect mesh dispatch is immediately followed by
/// a UAV barrier.
pub(crate) fn fence() -> bool {
    static FENCE: OnceLock<bool> = OnceLock::new();
    *FENCE.get_or_init(|| env_flag("LARP_MESH_FENCE"))
}

/// A vertex shader alone, with an empty root signature; its one point is
/// outside the clip volume.
const SOURCE: &str = r#"
[RootSignature("")]
float4 vs(uint id : SV_VertexID) : SV_Position { return float4(2, 2, 2, 1); }
"#;

/// The rest pipeline and its root signature.
pub(crate) struct Rest {
    pub(crate) root: ID3D12RootSignature,
    pub(crate) pso: ID3D12PipelineState,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Rest {}
// SAFETY: as above.
unsafe impl Sync for Rest {}

/// The rest pipeline, made on first use; `None` if it cannot be made
/// (logged once).
pub(crate) fn rest() -> Option<&'static Rest> {
    static REST: OnceLock<Option<Rest>> = OnceLock::new();
    REST.get_or_init(|| {
        let made = crate::host::host()
            .ok_or_else(windows::core::Error::empty)
            .and_then(|h| make(&h.device));
        match made {
            Ok(rest) => Some(rest),
            Err(e) => {
                tracing::warn!(error = %e, "no rest pipeline: mesh pipelines stay bound");
                None
            }
        }
    })
    .as_ref()
}

fn make(device: &ID3D12Device) -> windows::core::Result<Rest> {
    let mut code: Option<ID3DBlob> = None;
    // SAFETY: the source and names live through the calls; the blob's bytes
    // live while it does. Intel PSO/root-signature creation is serialized by
    // `with_intel_pso_lock` to avoid heap corruption inside igd12um64xe2.dll.
    unsafe {
        D3DCompile(
            SOURCE.as_ptr().cast(),
            SOURCE.len(),
            s!("mesh_rest"),
            None,
            None,
            s!("vs"),
            s!("vs_5_1"),
            0,
            0,
            &mut code,
            None,
        )?;
        let vs = code.ok_or_else(windows::core::Error::empty)?;
        let bytes = std::slice::from_raw_parts(vs.GetBufferPointer().cast::<u8>(), vs.GetBufferSize());
        let root: ID3D12RootSignature =
            crate::pipeline::host::compiler_guard::with_intel_pso_lock(|| {
                device.CreateRootSignature(0, bytes)
            })?;
        let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            VS: D3D12_SHADER_BYTECODE {
                pShaderBytecode: vs.GetBufferPointer(),
                BytecodeLength: vs.GetBufferSize(),
            },
            SampleMask: u32::MAX,
            RasterizerState: D3D12_RASTERIZER_DESC {
                FillMode: D3D12_FILL_MODE_SOLID,
                CullMode: D3D12_CULL_MODE_NONE,
                DepthClipEnable: true.into(),
                ..Default::default()
            },
            PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT,
            NumRenderTargets: 0,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        };
        let pso = crate::pipeline::host::compiler_guard::with_intel_pso_lock(|| {
            device.CreateGraphicsPipelineState(&desc)
        })?;
        Ok(Rest { root, pso })
    }
}

/// Records the rest pipeline (and its empty root signature; with
/// [`Mode::Draw`], its clipped point). The caller must rebind graphics root
/// signature, pipeline and (in `Draw` mode) topology afterwards.
pub(crate) fn record(list: &ID3D12GraphicsCommandList) -> bool {
    let mode = mode();
    if mode == Mode::Off {
        return false;
    }
    let Some(rest) = rest() else { return false };
    // SAFETY: an open list and live objects.
    unsafe {
        list.SetGraphicsRootSignature(&rest.root);
        list.SetPipelineState(&rest.pso);
        if mode == Mode::Draw {
            list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_POINTLIST);
            list.DrawInstanced(1, 1, 0, 0);
        }
    }
    COUNTS[1].fetch_add(1, Ordering::Relaxed);
    if mode == Mode::Draw {
        COUNTS[2].fetch_add(1, Ordering::Relaxed);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rest pipeline is made, and a list that binds it and draws its
    /// point, closes and runs with the device still alive.
    #[test]
    fn rest_pipeline_binds_draws_and_runs() {
        let Some(host) = crate::host::host() else { return };
        let rest = make(&host.device).expect("the rest pipeline");
        let list = host.new_list().unwrap();
        // SAFETY: an open list and live objects.
        unsafe {
            list.list.SetGraphicsRootSignature(&rest.root);
            list.list.SetPipelineState(&rest.pso);
            list.list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_POINTLIST);
            list.list.DrawInstanced(1, 1, 0, 0);
        }
        list.close();
        host.execute(&[&list]);
        // SAFETY: a plain query.
        assert!(unsafe { host.device.GetDeviceRemovedReason() }.is_ok());
    }
}
