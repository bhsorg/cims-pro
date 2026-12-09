!define CIMS_WINDOWS_DIR "${__FILEDIR__}"

!macro NSIS_HOOK_POSTINSTALL
  DeleteRegValue HKLM "Software\Microsoft\Windows\CurrentVersion\Run" "CIMS Pro"
  SetShellVarContext all
  CreateDirectory "$APPDATA\cims-pro\data"
  nsExec::ExecToLog 'icacls "$APPDATA\cims-pro" /grant *S-1-5-32-545:(OI)(CI)M /T /Q'
  nsExec::ExecToLog `powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "$$a = New-ScheduledTaskAction -Execute '$INSTDIR\${MAINBINARYNAME}.exe'; $$t = New-ScheduledTaskTrigger -AtLogOn; $$p = New-ScheduledTaskPrincipal -GroupId 'S-1-5-32-545' -RunLevel Limited; $$s = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances Parallel; Register-ScheduledTask -TaskName 'CIMS Pro' -Action $$a -Trigger $$t -Principal $$p -Settings $$s -Force"`
  ${IfNot} ${Silent}
    File "/oname=$TEMP\cims-rdpwrap.ps1" "${CIMS_WINDOWS_DIR}\install-rdpwrap.ps1"
    nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "$TEMP\cims-rdpwrap.ps1"'
    Delete "$TEMP\cims-rdpwrap.ps1"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  nsExec::ExecToLog 'taskkill /F /IM cims-pro.exe'
  nsExec::ExecToLog 'schtasks /Delete /TN "CIMS Pro" /F'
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
