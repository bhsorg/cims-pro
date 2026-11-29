!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Run" "CIMS Pro" '"$INSTDIR\${MAINBINARYNAME}.exe"'
  SetShellVarContext all
  CreateDirectory "$APPDATA\cims-pro\data"
  nsExec::ExecToLog 'icacls "$APPDATA\cims-pro" /grant *S-1-5-32-545:(OI)(CI)M /T /Q'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  nsExec::ExecToLog 'taskkill /F /IM cims-pro.exe'
  DeleteRegValue HKLM "Software\Microsoft\Windows\CurrentVersion\Run" "CIMS Pro"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Policies\System" "DisableTaskMgr"
  System::Call 'user32::FindWindowW(w "Shell_TrayWnd", i 0) i .r0'
  ${If} $0 != 0
    System::Call 'user32::ShowWindow(i r0, i 5)'
  ${EndIf}
  System::Call 'user32::FindWindowW(w "Shell_SecondaryTrayWnd", i 0) i .r1'
  ${If} $1 != 0
    System::Call 'user32::ShowWindow(i r1, i 5)'
  ${EndIf}
  SetShellVarContext all
  RMDir /r "$APPDATA\cims-pro"
!macroend
