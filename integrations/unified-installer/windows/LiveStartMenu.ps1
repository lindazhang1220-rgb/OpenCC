param(
  [Parameter(Mandatory)][ValidateSet('SetLive','Retire')][string]$Mode,
  [Parameter(Mandatory)][string]$ProgramsDirectory,
  [Parameter(Mandatory)][string]$InstallRoot,
  [Parameter(Mandatory)][string]$OwnershipPath,
  [switch]$CheckOnly
)
$ErrorActionPreference='Stop'
$group=Join-Path ([IO.Path]::GetFullPath($ProgramsDirectory)) 'OpenCC'
$app=Join-Path ([IO.Path]::GetFullPath($InstallRoot)) 'ui\OpenCC.exe'
$specs=@(
  @{name='OpenCC.lnk';arguments=''},
  @{name='OpenCC Live.lnk';arguments='--opencc-live'}
)
$owned=@{}
$hadOwnership=Test-Path -LiteralPath $OwnershipPath
if($hadOwnership){
  $record=Get-Content -LiteralPath $OwnershipPath -Raw -Encoding UTF8|ConvertFrom-Json
  if($record.schema -ne 'OpenCC.LiveStartMenu/1' -or $record.group -ine $group){throw 'Start-menu ownership record differs.'}
  foreach($entry in $record.entries){
    if($entry.name -notin $specs.name -or $entry.sha256 -notmatch '^[a-fA-F0-9]{64}$' -or $owned.ContainsKey($entry.name)){
      throw 'Invalid start-menu ownership entry.'
    }
    $owned[$entry.name]=$entry.sha256
  }
}
if(Test-Path -LiteralPath $group){
  $directory=Get-Item -LiteralPath $group -Force
  if(!$directory.PSIsContainer -or ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint)){
    throw 'Keep the existing user start-menu item.'
  }
}
function Test-OwnedLink([string]$Name){
  $path=Join-Path $group $Name
  if(!$owned.ContainsKey($Name) -or !(Test-Path -LiteralPath $path -PathType Leaf)){return $false}
  if((Get-Item -LiteralPath $path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){return $false}
  return (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ieq $owned[$Name]
}
if($Mode -eq 'Retire'){
  if(!$hadOwnership -or $CheckOnly){return}
  foreach($spec in $specs){
    if(Test-OwnedLink $spec.name){Remove-Item -LiteralPath (Join-Path $group $spec.name)}
  }
  if(Test-Path -LiteralPath $OwnershipPath){Remove-Item -LiteralPath $OwnershipPath}
  # Never recurse: user shortcuts and other files keep their folder.
  if(Test-Path -LiteralPath $group -PathType Container){
    try{[IO.Directory]::Delete($group,$false)}catch [IO.IOException]{}
  }
  return
}
foreach($spec in $specs){
  $path=Join-Path $group $spec.name
  if((Test-Path -LiteralPath $path) -and !(Test-OwnedLink $spec.name)){
    throw "Keep the existing user shortcut: $($spec.name)"
  }
}
# During initial installation the executable does not exist yet. Only check
# conflicts here. SetLive repeats the checks against the installed files.
if($CheckOnly){return}
if(!(Test-Path -LiteralPath $app -PathType Leaf)){throw 'Installed OpenCC application is missing.'}
[IO.Directory]::CreateDirectory($group)|Out-Null
[IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($OwnershipPath)))|Out-Null
$shell=New-Object -ComObject WScript.Shell
$entries=@{}
foreach($name in $owned.Keys){$entries[$name]=$owned[$name]}
try{
  foreach($spec in $specs){
    $path=Join-Path $group $spec.name
    # Recheck immediately before updating a link previously owned by this setup.
    if((Test-Path -LiteralPath $path) -and !(Test-OwnedLink $spec.name)){throw 'Start-menu shortcut changed during setup.'}
    $link=$shell.CreateShortcut($path)
    $link.TargetPath=$app
    $link.Arguments=$spec.arguments
    $link.WorkingDirectory=[IO.Path]::GetDirectoryName($app)
    $link.IconLocation=$app+',0'
    $link.Save()
    $entries[$spec.name]=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
    # Retain ownership after each successful write, even if the second fails.
    $rows=@(foreach($name in $entries.Keys){@{name=$name;sha256=$entries[$name]}})
    @{schema='OpenCC.LiveStartMenu/1';group=$group;entries=$rows}|ConvertTo-Json -Depth 4|
      Set-Content -LiteralPath $OwnershipPath -Encoding UTF8
  }
}finally{[void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell)}
