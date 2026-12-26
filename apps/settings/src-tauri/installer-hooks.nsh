Var PlayerEnded

; The service must not run while its file is replaced or removed.
!macro NSIS_HOOK_PREINSTALL
  nsExec::Exec 'taskkill /IM better-ambience-service.exe /F'
  Pop $PlayerEnded
!macroend

; An update doesn't take the music away: a service that ran before runs again.
!macro NSIS_HOOK_POSTINSTALL
  ${If} $PlayerEnded == 0
    Exec '"$INSTDIR\better-ambience-service.exe"'
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec 'taskkill /IM better-ambience-service.exe /F'
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Better Ambience"
!macroend
