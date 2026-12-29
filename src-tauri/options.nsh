!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode != 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Echo"
  ${EndIf}
!macroend
