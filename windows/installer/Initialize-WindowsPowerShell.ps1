# Normal NSIS starts system Windows PowerShell. A PS7 parent may pass its incompatible
# module path through NSIS; use only this PS5 child's own built-in modules.
if ($PSVersionTable.PSVersion.Major -le 5) {
  $openccSystemModules=[IO.Path]::Combine($PSHOME,'Modules')
  $env:PSModulePath=$openccSystemModules
  Import-Module -Name ([IO.Path]::Combine($openccSystemModules,'Microsoft.PowerShell.Utility','Microsoft.PowerShell.Utility.psd1')) -ErrorAction Stop
  Import-Module -Name ([IO.Path]::Combine($openccSystemModules,'Microsoft.PowerShell.Management','Microsoft.PowerShell.Management.psd1')) -ErrorAction Stop
}
