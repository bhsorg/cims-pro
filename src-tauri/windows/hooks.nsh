!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Run" "CIMS Pro" '"$INSTDIR\${MAINBINARYNAME}.exe"'
  SetShellVarContext all
  CreateDirectory "$APPDATA\cims-pro\data"
  nsExec::ExecToLog 'icacls "$APPDATA\cims-pro" /grant *S-1-5-32-545:(OI)(CI)M /T /Q'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKLM "Software\Microsoft\Windows\CurrentVersion\Run" "CIMS Pro"
!macroend
