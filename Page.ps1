$ErrorActionPreference='Stop'
$bin=Get-Item -LiteralPath "$PSScriptRoot\build\Baddel.exe"
$hash=(Get-FileHash -LiteralPath $bin.FullName -Algorithm SHA256).Hash
$size=[Math]::Round($bin.Length / 1024)
$html=(Get-Content -Raw -Encoding UTF8 -LiteralPath "$PSScriptRoot\Showcase.html").Replace('__HASH__',$hash).Replace('__SIZE__',"$size")
$html | Set-Content -LiteralPath "$PSScriptRoot\build\index.html" -Encoding UTF8
