; Código extra para el instalador NSIS (lo carga tauri.conf.json → bundle.windows.nsis.installerHooks).

; Al desinstalar: quitar "Iniciar con Windows" para que Windows no intente abrir
; un programa que ya no existe. En una actualización ($UpdateMode = 1) se respeta
; lo que eligió el usuario.
; El nombre "Pulse Monitor" es AUTOSTART_NAME de src/lib.rs.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Pulse Monitor"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "Pulse Monitor"
  ${EndIf}
!macroend
