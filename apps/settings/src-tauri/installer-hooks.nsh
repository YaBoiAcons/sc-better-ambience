; The service must not run while its file is replaced or removed.
!macro NSIS_HOOK_PREINSTALL
  nsExec::Exec 'taskkill /IM better-ambience-service.exe /F'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec 'taskkill /IM better-ambience-service.exe /F'
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Better Ambience"
!macroend
