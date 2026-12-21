; Preserve the existing Tauri product identity so personal upgrades reuse the old directory.
!macro NSIS_HOOK_PREINSTALL
  !if "${INSTALLMODE}" == "perMachine"
    ReadRegStr $0 HKCU "${UNINSTKEY}" "UninstallString"
  !else
    ReadRegStr $0 HKLM "${UNINSTKEY}" "UninstallString"
  !endif
  ${If} $0 != ""
    MessageBox MB_ICONSTOP|MB_OK "Another installation scope is present. Uninstall it first and leave app data unchecked to keep your profiles." /SD IDOK
    Abort
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !if "${INSTALLMODE}" == "perMachine"
    FileOpen $0 "$INSTDIR\machine.install" w
    FileWrite $0 "all-users"
    FileClose $0
  !else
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
  !endif
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !if "${INSTALLMODE}" == "perMachine"
    Delete "$INSTDIR\machine.install"
  !endif
!macroend
