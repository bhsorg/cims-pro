# Optional RDP Wrapper installer prompt shown during interactive CIMS Pro setup
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

[System.Windows.Forms.Application]::EnableVisualStyles()

$form = New-Object System.Windows.Forms.Form
$form.Text = "CIMS Pro - Optional Component"
$form.Size = New-Object System.Drawing.Size(440, 220)
$form.StartPosition = "CenterScreen"
$form.FormBorderStyle = "FixedDialog"
$form.MaximizeBox = $false
$form.MinimizeBox = $false
$form.TopMost = $true

$title = New-Object System.Windows.Forms.Label
$title.Text = "Multi-User Thin Client / RDP Setup (Optional)"
$title.Font = New-Object System.Drawing.Font("Segoe UI", 10, [System.Drawing.FontStyle]::Bold)
$title.Location = New-Object System.Drawing.Point(18, 16)
$title.Size = New-Object System.Drawing.Size(390, 24)
$form.Controls.Add($title)

$chk = New-Object System.Windows.Forms.CheckBox
$chk.Text = "Install RDP Wrapper (for Multi-User RDP / Thin Client)"
$chk.Font = New-Object System.Drawing.Font("Segoe UI", 9.5)
$chk.Location = New-Object System.Drawing.Point(18, 52)
$chk.Size = New-Object System.Drawing.Size(390, 24)
$chk.Checked = $false
$form.Controls.Add($chk)

$note = New-Object System.Windows.Forms.Label
$note.Text = "When checked, Setup downloads official RDPWrap v1.6.2 + latest rdpwrap.ini from GitHub, adds a Windows Defender exclusion, and enables multi-session RDP. Internet connection is required."
$note.Font = New-Object System.Drawing.Font("Segoe UI", 8.5)
$note.ForeColor = [System.Drawing.Color]::DimGray
$note.Location = New-Object System.Drawing.Point(18, 82)
$note.Size = New-Object System.Drawing.Size(390, 52)
$form.Controls.Add($note)

$btnContinue = New-Object System.Windows.Forms.Button
$btnContinue.Text = "Continue"
$btnContinue.Font = New-Object System.Drawing.Font("Segoe UI", 9)
$btnContinue.Location = New-Object System.Drawing.Point(318, 142)
$btnContinue.Size = New-Object System.Drawing.Size(90, 30)
$btnContinue.DialogResult = [System.Windows.Forms.DialogResult]::OK
$form.AcceptButton = $btnContinue
$form.Controls.Add($btnContinue)

$result = $form.ShowDialog()
if ($result -ne [System.Windows.Forms.DialogResult]::OK -or -not $chk.Checked) {
    exit 0
}

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

    $installDir = Join-Path $env:ProgramFiles "RDP Wrapper"
    if (-not (Test-Path $installDir)) {
        New-Item -ItemType Directory -Path $installDir -Force | Out-Null
    }

    try {
        Add-MpPreference -ExclusionPath $installDir -ErrorAction SilentlyContinue
    } catch {}

    $zipPath = Join-Path $env:TEMP "RDPWrap-v1.6.2.zip"
    $zipUrl = "https://github.com/stascorp/rdpwrap/releases/download/v1.6.2/RDPWrap-v1.6.2.zip"
    Invoke-WebRequest -Uri $zipUrl -OutFile $zipPath -UseBasicParsing -TimeoutSec 45

    Expand-Archive -Path $zipPath -DestinationPath $installDir -Force
    Remove-Item -Path $zipPath -Force -ErrorAction SilentlyContinue

    $iniUrl = "https://raw.githubusercontent.com/sebaxakerhtc/rdpwrap.ini/master/rdpwrap.ini"
    $iniPath = Join-Path $installDir "rdpwrap.ini"
    try {
        Invoke-WebRequest -Uri $iniUrl -OutFile $iniPath -UseBasicParsing -TimeoutSec 30
    } catch {}

    $instExe = Join-Path $installDir "RDPWInst.exe"
    if (Test-Path $instExe) {
        Start-Process -FilePath $instExe -ArgumentList "-i -o" -Wait -NoNewWindow
        [System.Windows.Forms.MessageBox]::Show(
            "RDP Wrapper installed successfully in:`n$installDir",
            "RDP Wrapper Setup",
            [System.Windows.Forms.MessageBoxButtons]::OK,
            [System.Windows.Forms.MessageBoxIcon]::Information
        ) | Out-Null
    } else {
        throw "RDPWInst.exe was not found after extraction."
    }
} catch {
    [System.Windows.Forms.MessageBox]::Show(
        "RDP Wrapper installation failed (CIMS Pro setup will continue):`n$($_.Exception.Message)",
        "RDP Wrapper Setup",
        [System.Windows.Forms.MessageBoxButtons]::OK,
        [System.Windows.Forms.MessageBoxIcon]::Warning
    ) | Out-Null
}
