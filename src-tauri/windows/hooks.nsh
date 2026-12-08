; WindDock hooks for the Tauri 2 NSIS installer (`bundle.windows.nsis.installerHooks`).
; See docs/DECISIONS.md (steps 8 and 9b).
;
; - Before installing over, or uninstalling, an existing copy: `WindDock.exe --quit` asks the
;   running app to quit the normal way, which restores the native taskbar. The template's own
;   check then only kills what is left. A plain kill would also kill the taskbar watchdog (same
;   exe name) and could leave the taskbar hidden.
; - On uninstall (not on update): `WindDock.exe --restore-wallpaper` gives back the wallpaper
;   that was there before WindDock changed it (if it did), remove the "start with Windows" value
;   of HKCU\...\Run, and ask whether to delete the settings and themes
;   (%APPDATA%\com.winddock.app), unless the "delete app data" box of the confirm page is already
;   ticked.
;
; This file is included before the language files, so a LangString cannot be declared here:
; the message is picked at run time from $LANGUAGE instead (1036 = French).

!define WINDDOCK_LANG_FRENCH 1036

!macro WINDDOCK_QUIT_RUNNING_APP
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    DetailPrint "Closing ${PRODUCTNAME}..."
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --quit'
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro WINDDOCK_QUIT_RUNNING_APP
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro WINDDOCK_QUIT_RUNNING_APP
  ${If} $UpdateMode <> 1
    ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
      DetailPrint "Restoring your wallpaper..."
      ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --restore-wallpaper'
    ${EndIf}
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"
    ${IfNot} ${Silent}
    ${AndIf} $PassiveMode <> 1
    ${AndIf} $DeleteAppDataCheckboxState <> 1
      ${If} $LANGUAGE = ${WINDDOCK_LANG_FRENCH}
        MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Supprimer aussi vos réglages et vos thèmes WindDock ?$\n$\nChoisissez Non pour les garder pour une prochaine installation." /SD IDNO IDNO winddock_keep_data
      ${Else}
        MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Also delete your WindDock settings and themes?$\n$\nChoose No to keep them for a later installation." /SD IDNO IDNO winddock_keep_data
      ${EndIf}
      StrCpy $DeleteAppDataCheckboxState 1
      winddock_keep_data:
    ${EndIf}
  ${EndIf}
!macroend
