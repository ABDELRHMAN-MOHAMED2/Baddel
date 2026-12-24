$ErrorActionPreference='Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    & "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /platform:x64 /out:build\Measure.exe /codepage:65001 /reference:System.Drawing.dll Measure.cs
    if ($LASTEXITCODE -ne 0) {throw 'Measurement build failed'}
    .\build\Measure.exe images
    if ($LASTEXITCODE -ne 0) {throw 'Use an isolated BaddelTest- desktop with English and Arabic layouts. Check the test output.'}
    .\build\Measure.exe
    if ($LASTEXITCODE -ne 0) {throw 'Measurement failed'}
} finally { Pop-Location }
