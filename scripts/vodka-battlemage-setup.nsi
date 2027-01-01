; Vodka Battlemage per-user Windows installer (NSIS 3.x / MUI2)
; Installs into %LOCALAPPDATA%\VodkaBattlemage (no admin / UAC required).

Unicode True

!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "2.1.0"
!endif
!ifndef PAYLOAD
  !error "PAYLOAD must be defined (/DPAYLOAD=path)"
!endif
!ifndef ICON
  !error "ICON must be defined (/DICON=path)"
!endif
!ifndef LICENSE_FILE
  !error "LICENSE_FILE must be defined (/DLICENSE_FILE=path)"
!endif
!ifndef OUTFILE
  !error "OUTFILE must be defined (/DOUTFILE=path)"
!endif

!define APP_NAME "Vodka Battlemage"
!define APP_ID "VodkaBattlemage"
!define PUBLISHER "popeyexgamer-dev (Vodka Battlemage Community)"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_ID}"
!define APP_KEY "Software\${APP_ID}"

Name "${APP_NAME} ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\${APP_ID}"
InstallDirRegKey HKCU "${APP_KEY}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show
ShowUnInstDetails show

; Modern UI configuration
!define MUI_ABORTWARNING
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_WELCOMEPAGE_TITLE "Install ${APP_NAME} ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "This wizard installs ${APP_NAME} (Intel Arc B580 / B570 optimized compatibility layer & simple launcher) into your user folder (no administrator rights needed).$\r$\n$\r$\nIMPORTANT: Contains NO game files. For original, legally owned game copies only. Provided AS-IS under GPL-3.0-or-later with no warranty.$\r$\n$\r$\nAfter installation, open ${APP_NAME}, pick your game folder, and click Play — required official runtimes (D3D12, Intel XeSS/FG, SDL3) download automatically."
!define MUI_LICENSEPAGE_TEXT_TOP "Please review the GPL-3.0 license and legal disclaimer (original copies only, AS-IS, no liability) before installing."
!define MUI_FINISHPAGE_RUN "$INSTDIR\VodkaBattlemage.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"
!define MUI_FINISHPAGE_NOAUTOCLOSE

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${LICENSE_FILE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Polish"

Section "Install" SecInstall
  SetOutPath "$INSTDIR"

  ; Clean old shader-replace before extracting v2.0 shaders (preserves user-downloaded runtimes/bindings)
  RMDir /r "$INSTDIR\shader-replace"
  File /r "${PAYLOAD}\*.*"

  WriteRegStr HKCU "${APP_KEY}" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  SectionGetSize ${SecInstall} $0

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\VodkaBattlemage.exe,0"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0

  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\VodkaBattlemage.exe" "" "$INSTDIR\VodkaBattlemage.exe" 0
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\VodkaBattlemage.exe" "" "$INSTDIR\VodkaBattlemage.exe" 0
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  Delete "$INSTDIR\VodkaBattlemage.exe"
  Delete "$INSTDIR\vodka.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\DISCLAIMER.md"
  Delete "$INSTDIR\THIRD_PARTY_LICENSES.md"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir /r "$INSTDIR\shader-replace"
  RMDir /r "$INSTDIR\scripts"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${APP_KEY}"
SectionEnd
