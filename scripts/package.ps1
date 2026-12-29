$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
New-Item -ItemType Directory -Force -Path release,.cache\pack | Out-Null
$compiler="$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
$flags=@('/nologo','/target:winexe','/optimize+','/platform:x64','/win32icon:src-tauri\icons\icon.ico','/r:Microsoft.CSharp.dll','/r:System.Drawing.dll','/r:System.Windows.Forms.dll')
function Compress-EchoPayload($source,$target){
 $content=[IO.File]::ReadAllBytes((Resolve-Path $source))
 $stream=[IO.File]::Create("$PWD\$target")
 $zip=New-Object IO.Compression.GZipStream($stream,[IO.Compression.CompressionMode]::Compress)
 try{$zip.Write($content,0,$content.Length)}finally{$zip.Dispose();$stream.Dispose()}
}
$exe="src-tauri\target\release\echo.exe"
if(!(Test-Path $exe)){throw "Build Echo first"}
if([Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Resolve-Path $exe))).Contains('qa-result.txt')){throw 'Refusing to package a QA build'}
& $compiler @flags /define:UNINSTALL /out:.cache\pack\Uninstall.exe installer\Setup.cs
if($LASTEXITCODE){throw "Uninstaller compile failed"}
Compress-EchoPayload $exe .cache\pack\app.gz
Compress-EchoPayload .cache\pack\Uninstall.exe .cache\pack\remove.gz
$resources=@('/resource:.cache\pack\app.gz,payload','/resource:.cache\pack\remove.gz,remove')
& $compiler @flags @resources /define:QA /out:.cache\pack\Check.exe installer\Setup.cs
if($LASTEXITCODE){throw "Test compile failed"}
$proc=Start-Process -FilePath "$PWD\.cache\pack\Check.exe" -ArgumentList '--check' -WindowStyle Hidden -Wait -PassThru
if($proc.ExitCode){throw "Payload unpack failed"}
$check=Get-Content -LiteralPath .cache\pack\qa-path.txt -Raw
foreach($file in @(@($exe,"Echo.exe"),@(".cache\pack\Uninstall.exe","Uninstall.exe"))){
 if((Get-FileHash $file[0]).Hash -ne (Get-FileHash (Join-Path $check $file[1])).Hash){throw "Payload mismatch"}
}
Write-Output 'PASS installer extraction and SHA-256 comparison'
& $compiler @flags @resources /out:release\Echo-1.0.0-x64-Setup.exe installer\Setup.cs
if($LASTEXITCODE){throw "Installer compile failed"}
Copy-Item $exe release\Echo-1.0.0-x64.exe
Get-ChildItem release\*.exe | Select-Object Name,Length

