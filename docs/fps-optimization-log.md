# Dziennik prób optymalizacji FPS — Vodka Battlemage (Intel Arc B580 / B570)

> **Sprzęt referencyjny:** Intel Arc B580 12 GB (Xe2 Battlemage, sterownik `32.0.101.9261`), AMD Ryzen 7 5800X (8C/16T), 24 GB RAM, Windows 11, GTA VI `game_scarlett_master.exe` (`1.0.2.1`).  
> **Cel pliku:** Centralna lista wszystkich sprawdzonych metod podnoszenia FPS i stabilności — co realnie zadziałało, co nie przyniosło efektu lub powodowało crashe (żeby tego nie powtarzać), oraz co warto jeszcze przetestować.

---

## 1. Co ZADZIAŁAŁO i zostało wdrożone (realny zysk FPS / płynności)

| # | Zmiana / Optymalizacja | Efekt (FPS / Płynność / Jakość) | Status |
|---|------------------------|----------------------------------|--------|
| 1 | **Silnik v2.0 (baza `battlemage-unified v0.8.0` Xe2 DXIL)** — `Wave16`, `INTEL_NATIVE_F16`, `RAW_LOAD_FUSE`, `BOUNDED_BIAS`, `SCALAR_LOAD_FUSE`, `HOST_TABLE_HOIST/LCA`, `WAVE64_BALLOT_CACHE`, `PERM_UBFE`, `RAY_ORDERED`, `setter_dedup`, `LARP_FAST_HEAP_TABLES`, `LARP_COPY_ENGINE=early` | Przejście z wąskiego gardła CPU (~22 FPS, 0% GPU wait) do **98% użycia GPU**, płaski frametime, **6h 32m ciągiem (470 029 klatek) bez ani jednego crasha GPU** | **AKTYWNE (v2.0+)** |
| 2 | **`LARP_MESH_REST=Sig` + `LARP_MESH_RUN=1` (`kept=4`)** | Utrzymuje kolejne mesh draw calle bez zrywania graphics root signature (~1 433 zachowanych wywołań/klatkę) i usuwa crashe `0x887A0005`/`0x887A0006` w `ExecuteIndirect` | **AKTYWNE (v2.0+)** |
| 3 | **`LARP_DISPATCH_OVERLAP=skinning` (domyślnie WŁ. w silniku v2.0)** | Nakłada 2 000–3 700 drobnych dispatchy skinningu (phase 58) przez `ExecuteIndirect` zamiast serializacji na sterowniku `9261` (~10× szybszy skinning w scenach z postaciami) | **AKTYWNE (v2.0+)** |
| 4 | **XeSS Balanced (`0.58`, `1114×626 → 1080p`) + wyostrzenie `0.45` + XeSS FG (`2x/3x/4x`) + XeLL** | ~+20–25% FPS bazowego względem XeSS Quality (`0.667`, `1280×720`) przy bardzo ostrym obrazie na rdzeniach XMX (~30+ FPS bazowo / ~60+ FPS z FG 2x) | **AKTYWNE (domyślny profil v2.0+)** |
| 5 | **Budżet VRAM `--stream-budget 4600` (B580) / `3800` (B570) + `LARP_FG_BACKEND=default` + `LARP_MFG_UNLOCKER=0`** | Blokuje wyciek tekstur do systemowego RAM po PCIe (`+0.5 GB Shared` ze starego `menu_style.ini`) i nie ładuje Streamline na Intel Arc | **AKTYWNE (v2.0+)** |
| 6 | **`ssro_sample_count = 1`** (zamiast `2`) przy `water_reflection_res = 1024×512`, `reflection_quality = medium`, `global_illumination_quality = medium` | +4–5 FPS w scenach z dużą ilością wody (np. na moście) przy zachowaniu czystych odbić wody i szyb | **AKTYWNE (`Resetuj grafikę` / świeży install v2.0+)** |
| 7 | **Pełna kompilacja shaderów (`LARP_LAZY_PIPELINES=0`)** | Eliminuje przycięcia (shader compile stutter) przy jeździe i zmianie lokacji kosztem jednorazowego dłuższego startu | **AKTYWNE (v2.0+)** |
| 8 | **Lekki HUD F9 (2 Hz / `500 ms`, poll `100 ms`) + usunięcie podwójnego rasteryzowania Menu F10 (`GDI_OK: OnceLock`)** | ~50% mniej pracy CPU i kopiowania tekstur HUD na GPU, brak spadków płynności przy otwartym F10 | **AKTYWNE (v2.0+)** |
| 9 | **Tryb ekranu `borderless`** | Najrówniejszy frame pacing XeSS FG 2x, mniej mikroprzycięć i błyskawiczny Alt+Tab na Windows 11 / Intel Arc | **AKTYWNE (zalecane)** |
| 10 | **Smart List Cut (`LARP_LIST_CUT_SMART=1` + `SEND_AS_PREPARED=1` + `CUT=448`)** *(w starszym silniku `vodka v1.2`)* | +11% natywnego FPS i -65% przycięć w starym `vodka` | Zastąpione w v2.0 przez szybszy `mesh_run` + `LIST_CUT=192` + `kept=4` |
| 11 | **Automatyczny tryb Anti-Swap dla ≤16 GB RAM (`v2.1.0`)** — auto-wykrywanie `ram_mb <= 18432` → `--stream-budget 2600` (`2200` przy <16 GB), `LARP_KEEP_DRAWN_PIPELINES=0`, `LARP_PIPELINE_BLOBS_MEMORY_MB=128`, `LARP_PRELOAD_THREADS=2`, `LARP_CARD_COMPACT=1`, `LARP_GEOMETRY_CHUNK_MB=2`, `DARNER_DSTORAGE_WORKERS=2`, `DARNER_DSTORAGE_STAGING_MB=16` + profil `settings.ini` 16 GB (`texture_detail = 2 levels down`, `water_reflection_res = 512×256`) | Zbija zużycie RAM o **~3–4,5 GB** na PC z 16 GB RAM (eliminuje mielenie `pagefile.sys` dające ~10 FPS i oszczędza TBW dysku SSD), przy **zerowym** wpływie na PC z 24/32+ GB RAM i **zerowej** przebudowie cache shaderów (`Cache: NONE`) | **AKTYWNE (v2.1.0+)** |

---

## 2. Co NIE pomogło na FPS lub powodowało crashe (NIE POWTARZAĆ)

| # | Próba | Wynik / Powód odrzucenia |
|---|-------|--------------------------|
| 1 | **Wyłączenie post-processingu (`LARP_DEPTH_OF_FIELD=0`, `LARP_VIGNETTE=0`, `LARP_DARK_EDGES=0`, `LARP_HEAT_HAZE=0`)** | Lekki spadek zużycia VRAM, ale **brak zauważalnego wzrostu FPS** (na B580 FPS nadal nie dobijał do 30 w cięższej scenie). |
| 2 | **`LARP_ARC_LISTS_AHEAD=1024`** *(w `v2.0.0`)* | Okazjonalny reset GPU `0x887A0006` (np. podczas wsiadania do auta przy `289` listach w locie). **Cofnięte do stabilnego `640` w `v2.0.1`.** |
| 3 | **`LARP_SKIP_BINK=1`** *(w `v1.2.0` i `v2.0.0`)* | Nie daje FPS w grze, a ucina niepętlące się filmiki Bink wewnątrz misji/konsoli → powtarzalny crash skryptu `0xc0000005` (`read 0x2c`, `+0x3de5030`) w misji *Feng Shui / Tenebrae Lux*. **Zastąpione przez `LARP_SKIP_BINK=0` + `LARP_SKIP_INTRO=1` w `v2.0.1`.** |
| 4 | **`LARP_LIST_CUT=512` bez `mesh_rest`** | Przepełnienie pierwszego bloku 64 KiB pamięci komend na Intel Arc → crashe `DXGI_ERROR_DEVICE_REMOVED`. |
| 5 | **`LARP_LAZY_PIPELINES=1` w normalnej grze** | Szybsze uruchomienie, ale powoduje wyraźne przycięcia i spadki FPS podczas jazdy i zmiany lokacji. (Używać tylko do szybkich benchmarków dev). |
| 6 | **`stream_budget = 6000` (stary `menu_style.ini`) / brak limitu z FG** | Wylewanie tekstur do RAM po PCIe (`+0.5 GB Shared`) → wolniejsze próbkowanie tekstur i gorszy 1% low. |
| 7 | **Profil `Series X` + Native 1080p (`1.0`) + FG 2x** | Zbyt duże obciążenie GPU i VRAM na 10–12 GB Arc — niższy bazowy FPS i wyższe ryzyko wycieku do Shared RAM niż `Series S` + XeSS Balanced/Quality. |
| 8 | **`LARP_ASYNC_COMPUTE_QUEUE=1` przy aktywnym XeSS FG** | Znany konflikt `CCS0` RT-BLAS TDR na Battlemage (silnik celowo wymusza `DIRECT` przy FG). |
| 9 | **`LARP_D3D12_DRED=hw` / `=1` na stałe** | Narzut diagnostyczny D3D12; nie zapobiega crashom (zmienia jedynie timing). Włączać tylko przy łapaniu konkretnego crasha. |
| 10 | **Zostawienie `ssro_sample_count = 2` + `upscaler_mode = quality` z FG 2x** | Na moście nad wodą bazowy FPS spadał do ~24 FPS (sam XeSS FG 2x zabiera ok. 15–20% zasobów GPU na generowanie klatek). |

---

## 3. Pomysły do ewentualnego przetestowania w przyszłości (jeszcze NIESPRAWDZONE)

- [ ] **`LARP_DISPATCH_OVERLAP=all`** (zamiast samego `skinning`) — sprawdzić A/B zysk FPS na B580 oraz czy nie wprowadza żadnych artefaktów graficznych w świecie/wodzie/cieniach.
- [ ] **`LARP_LIST_CUT_UNCLAMPED=1` + `LARP_LIST_CUT=256`** (z zachowanym `kept=4` i `mesh_run=1`) — sprawdzić, czy zmniejsza narzut CPU bez przepełnienia 64 KiB pamięci komend.
- [ ] **`LARP_RT=gi` (tryb LiteGi)** — zmierzyć zysk FPS vs różnica w oświetleniu (potencjalny opcjonalny preset „Max FPS” dla słabszych kart / B570).
- [ ] **Profilowanie pojedynczych faz GPU (`cardzones` / Intel PresentMon)** — zidentyfikować najcięższy pass w ms w scenach 24–30 FPS (np. na moście i w gęstym mieście), żeby optymalizować dokładnie to, co zajmuje najwięcej czasu GPU.
- [ ] **Testy sterowników Intel Arc nowszych niż `32.0.101.9261`** — sprawdzać przy kolejnych aktualizacjach Intela, czy poprawiono serializację `Dispatch` i narzut XeSS FG.
