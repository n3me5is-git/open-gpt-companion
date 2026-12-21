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

!macro NSIS_HOOK_POSTINSTALL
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
