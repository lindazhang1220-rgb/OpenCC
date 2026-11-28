param([string]$ErrorPath,[string]$ResultsPath,[long]$OwnerWindow=0,[ValidateSet(0,1)][int]$Retryable=0,[ValidateSet(0,1)][int]$Completed=0)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Initialize-WindowsPowerShell.ps1"
. "$PSScriptRoot/InstallerFailureDialog.ps1"
$dialog=$null
$owner=$null
$response=20
try {
  $message=Get-OpenCCInstallerDialogMessage $ErrorPath $ResultsPath ($Completed -eq 1)
  $dialog=New-OpenCCInstallerFailureDialog $message ($Retryable -eq 1) ($Completed -eq 1)
  if ($OwnerWindow -ne 0) {
    $owner=New-OpenCCInstallerFailureOwner $OwnerWindow
    $result=$dialog.Form.ShowDialog($owner)
  } else { $result=$dialog.Form.ShowDialog() }
  if ($Retryable -eq 1 -and $result -eq [Windows.Forms.DialogResult]::Retry) { $response=10 }
} finally {
  if ($null -ne $dialog) { $dialog.Form.Dispose() }
}
exit $response
