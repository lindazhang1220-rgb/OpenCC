# Installer presentation only. File transactions and busy-process detection stay in WindowsSetup.ps1.
function New-OpenCCInstallerFailureOwner([long]$OwnerWindow) {
  Add-Type -AssemblyName System.Windows.Forms
  if (-not ('OpenCCInstallerOwner' -as [type])) {
    Add-Type -ReferencedAssemblies System.Windows.Forms -TypeDefinition 'public sealed class OpenCCInstallerOwner : System.Windows.Forms.IWin32Window { public System.IntPtr Handle { get; private set; } public OpenCCInstallerOwner(long handle) { Handle = new System.IntPtr(handle); } }'
  }
  return [OpenCCInstallerOwner]::new($OwnerWindow)
}

function Get-OpenCCInstallerFailureMessage([string]$ErrorPath) {
  $fallback='Operation incomplete. Existing files and recovery records have been preserved. Review the installation details before trying again.'
  if (![IO.File]::Exists($ErrorPath)) { return $fallback }
  $section=''
  foreach ($line in [IO.File]::ReadAllLines($ErrorPath)) {
    if ($line.StartsWith('[')) { $section=$line; continue }
    if ($section -eq '[Failure]' -and $line.StartsWith('Message=')) {
      $message=$line.Substring(8)
      if ($message.Trim()) { return $message }
    }
  }
  return $fallback
}

function Get-OpenCCInstallerDialogMessage([string]$ErrorPath,[string]$ResultsPath,[bool]$Completed) {
  if($ResultsPath -and [IO.File]::Exists($ResultsPath)){
    $result=[IO.File]::ReadAllText($ResultsPath).Trim()
    if($result){return $result}
  }
  if($Completed){return 'The operation completed. Application results could not be displayed.'}
  return Get-OpenCCInstallerFailureMessage $ErrorPath
}

function New-OpenCCInstallerFailureDialog([string]$Message,[bool]$Retryable,[bool]$Completed=$false) {
  Add-Type -AssemblyName System.Windows.Forms
  Add-Type -AssemblyName System.Drawing
  [Windows.Forms.Application]::EnableVisualStyles()
  $form=[Windows.Forms.Form]::new()
  $form.Name='OpenCCInstallerFailure'
  $form.Text='OpenCC'
  $form.Font=[Drawing.Font]::new('Segoe UI',9)
  $form.AutoScaleMode=[Windows.Forms.AutoScaleMode]::Font
  $form.ClientSize=[Drawing.Size]::new(720,400)
  $form.MinimumSize=[Drawing.Size]::new(640,360)
  $form.StartPosition=[Windows.Forms.FormStartPosition]::CenterParent
  $form.ShowInTaskbar=$false
  $form.MinimizeBox=$false

  $layout=[Windows.Forms.TableLayoutPanel]::new()
  $layout.Dock=[Windows.Forms.DockStyle]::Fill
  $layout.Padding=[Windows.Forms.Padding]::new(16)
  $layout.ColumnCount=1
  $layout.RowCount=4
  [void]$layout.ColumnStyles.Add([Windows.Forms.ColumnStyle]::new([Windows.Forms.SizeType]::Percent,100))
  foreach ($height in @(30,48)) { [void]$layout.RowStyles.Add([Windows.Forms.RowStyle]::new([Windows.Forms.SizeType]::Absolute,$height)) }
  [void]$layout.RowStyles.Add([Windows.Forms.RowStyle]::new([Windows.Forms.SizeType]::Percent,100))
  [void]$layout.RowStyles.Add([Windows.Forms.RowStyle]::new([Windows.Forms.SizeType]::Absolute,46))
  $form.Controls.Add($layout)

  $title=[Windows.Forms.Label]::new()
  $title.Name='FailureTitle'
  $title.Dock=[Windows.Forms.DockStyle]::Fill
  $title.Text=if ($Completed) {'Application results'} elseif ($Retryable) {'Applications are in use'} else {'Operation incomplete'}
  $title.Font=[Drawing.Font]::new($form.Font,[Drawing.FontStyle]::Bold)
  $layout.Controls.Add($title,0,0)
  $guide=[Windows.Forms.Label]::new()
  $guide.Dock=[Windows.Forms.DockStyle]::Fill
  $guide.Text=if ($Completed) {'Review the version, location and result for each application.'} elseif ($Retryable) {'Save your work and close the applications listed below normally. Click Retry to continue.'} else {'Review the result for each application and any retained recovery record.'}
  $layout.Controls.Add($guide,0,1)

  $details=[Windows.Forms.TextBox]::new()
  $details.Name='FailureDetails'
  $details.AccessibleName=if($Completed){'Application results'}else{'Error details'}
  $details.Dock=[Windows.Forms.DockStyle]::Fill
  $details.Multiline=$true
  $details.ReadOnly=$true
  $details.WordWrap=$true
  $details.ScrollBars=[Windows.Forms.ScrollBars]::Vertical
  $details.MaxLength=[int]::MaxValue
  $details.Text=$Message
  $details.SelectionStart=0
  $details.SelectionLength=0
  $layout.Controls.Add($details,0,2)

  $buttons=[Windows.Forms.FlowLayoutPanel]::new()
  $buttons.Dock=[Windows.Forms.DockStyle]::Fill
  $buttons.FlowDirection=[Windows.Forms.FlowDirection]::RightToLeft
  $buttons.WrapContents=$false
  $buttons.Padding=[Windows.Forms.Padding]::new(0,10,0,0)
  $layout.Controls.Add($buttons,0,3)
  $cancel=[Windows.Forms.Button]::new()
  $cancel.Name='FailureCancel'
  $cancel.Text=if ($Retryable) {'Cancel'} else {'Close'}
  $cancel.Size=[Drawing.Size]::new(100,28)
  $cancel.DialogResult=[Windows.Forms.DialogResult]::Cancel
  $buttons.Controls.Add($cancel)
  $form.CancelButton=$cancel
  $retry=$null
  if ($Retryable) {
    $retry=[Windows.Forms.Button]::new()
    $retry.Name='FailureRetry'
    $retry.Text='Retry'
    $retry.Size=[Drawing.Size]::new(100,28)
    $retry.DialogResult=[Windows.Forms.DialogResult]::Retry
    $buttons.Controls.Add($retry)
    $form.AcceptButton=$retry
  } else { $form.AcceptButton=$cancel }
  if($env:OPENCC_SETUP_LANGUAGE -and (Test-Path -LiteralPath "$PSScriptRoot/setup-locales.json")){
    $pack=Get-Content -LiteralPath "$PSScriptRoot/setup-locales.json" -Raw -Encoding UTF8|ConvertFrom-Json
    $language=$pack|Where-Object locale -eq $env:OPENCC_SETUP_LANGUAGE|Select-Object -First 1
    if($language){
      $title.Text=if($Completed){$language.results}elseif($env:OPENCC_SETUP_ACTION -eq 'Repair' -and $language.repairFailed){$language.repairFailed}else{$language.failure}
      $guide.Text=if($Retryable){$language.busy}elseif($Completed){$language.success}else{$language.retry}
      $cancel.Text=if($Retryable){$language.cancel}else{$language.close}
      if($retry){$retry.Text=$language.tryAgain}
      if($language.locale -eq 'ar'){$form.RightToLeft='Yes';$form.RightToLeftLayout=$true}
    }
  }
  return [pscustomobject]@{Form=$form;Details=$details;Retry=$retry;Cancel=$cancel;Title=$title}
}
