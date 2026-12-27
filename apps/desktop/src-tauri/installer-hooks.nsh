; Windows 安装程序的附加步骤。
;
; Windows 不允许覆盖或删除正在运行的程序，而后台服务在窗口关闭后仍会运行，
; 因此安装和卸载之前都要先停止它。下次打开应用时会重新启动。

!macro STOP_SERVICE
  ${If} ${FileExists} "$INSTDIR\codex-auto-continue.exe"
    nsExec::Exec '"$INSTDIR\codex-auto-continue.exe" stop'
    Pop $0
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro STOP_SERVICE
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; 更新时也可能运行卸载程序，此时需要保留用户的自启设置。
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$INSTDIR\codex-auto-continue.exe"
    nsExec::Exec '"$INSTDIR\codex-auto-continue.exe" autostart disable'
    Pop $0
  ${EndIf}
  !insertmacro STOP_SERVICE
!macroend
