; Preserve the existing Tauri product identity so personal upgrades reuse the old directory.
!macro NSIS_HOOK_PREINSTALL
  ${If} $MultiUser.InstallMode == "AllUsers"
    ReadRegStr $0 HKCU "${UNINSTKEY}" "UninstallString"
  ${Else}
    ReadRegStr $0 HKLM "${UNINSTKEY}" "UninstallString"
  ${EndIf}
  ${If} $0 != ""
    MessageBox MB_ICONSTOP|MB_OK "Another installation scope is present. Uninstall it first and leave app data unchecked to keep your profiles." /SD IDOK
    Abort
  ${EndIf}
!macroend

; NSIS runs as a 32-bit process even for an x64 payload. SHFILEINFOW is
; 692 bytes (HICON, iIcon, attributes, WCHAR[260], WCHAR[80]).
; Query the EXE, never a shortcut or its overlay. No HICON is requested.
!macro OGC_REFRESH_ICON
  Push $0
  Push $1
  Push $2
  StrCpy $0 "$INSTDIR\${MAINBINARYNAME}.exe"
  System::Alloc 692
  Pop $1
  ${If} $1 != 0
    ; SHGFI_SYSICONINDEX
    System::Call 'shell32::SHGetFileInfoW(w r0, i 0, p r1, i 692, i 0x4000) p.r2'
    ${If} $2 != 0
      System::Call '*$1(p, i .r2)'
      ${If} $2 >= 0
        System::Call 'shell32::SHUpdateImageW(w r0, i 0, i 0, i r2)'
      ${EndIf}
    ${EndIf}
    System::Free $1
  ${EndIf}
  ; SHCNE_UPDATEITEM, SHCNF_PATHW | SHCNF_FLUSHNOWAIT.
  System::Call 'shell32::SHChangeNotify(i 0x2000, i 0x2005, w r0, p 0)'
  Pop $2
  Pop $1
  Pop $0
!macroend

!macro OGC_NOTIFY_LINK PATH
  ${If} ${FileExists} "${PATH}"
    System::Call 'shell32::SHChangeNotify(i 0x2000, i 0x2005, w "${PATH}", p 0)'
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro OGC_REFRESH_ICON
  !insertmacro OGC_NOTIFY_LINK "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  ${If} $AppStartMenuFolder != ""
    !insertmacro OGC_NOTIFY_LINK "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
  ${EndIf}
  !insertmacro OGC_NOTIFY_LINK "$DESKTOP\${PRODUCTNAME}.lnk"
  !insertmacro OGC_NOTIFY_LINK "$APPDATA\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\${PRODUCTNAME}.lnk"
  ${If} $MultiUser.InstallMode == "AllUsers"
    ClearErrors
    FileOpen $0 "$INSTDIR\machine.install" w
    IfErrors markerFailed
    FileWrite $0 "all-users"
    FileClose $0
    IfErrors markerFailed
    Goto markerDone
    markerFailed:
      Abort "Cannot record all-users installation."
    markerDone:
  ${Else}
    ${If} $UpdateMode <> 1
    ${AndIf} $PassiveMode <> 1
    ${AndIfNot} ${Silent}
      IfFileExists "$APPDATA\${BUNDLEID}\settings.json" doneStartup
      StrCpy $1 "Start Open GPT Companion in the tray when you sign in to Windows?"
      ${If} $LANGUAGE == 1040
        StrCpy $1 "Avvia Open GPT Companion nell'area di notifica all'accesso a Windows?"
      ${EndIf}
      MessageBox MB_YESNO|MB_DEFBUTTON2 "$1" /SD IDNO IDNO doneStartup
      WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}" '"$INSTDIR\${MAINBINARYNAME}.exe" --tray'
      CreateDirectory "$APPDATA\${BUNDLEID}"
      FileOpen $0 "$APPDATA\${BUNDLEID}\startup.once" w
      FileWrite $0 "1"
      FileClose $0
      doneStartup:
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ReadRegStr $0 HKCU "Software\Classes\*\shell\OpenGPTCompanion" "Owner"
  ${If} $0 == "$INSTDIR\${MAINBINARYNAME}.exe"
  ${AndIf} $UpdateMode != 1
    Delete "$APPDATA\Microsoft\Windows\SendTo\Open GPT Companion.lnk"
    DeleteRegKey HKCU "Software\Classes\*\shell\OpenGPTCompanion"
  ${EndIf}
  ${If} $MultiUser.InstallMode == "AllUsers"
    Delete "$INSTDIR\machine.install"
  ${EndIf}
!macroend
