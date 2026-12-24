param([switch]$Verify)
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    $rustc=if(Test-Path '..\toolchain\bin\rustc.exe'){(Resolve-Path '..\toolchain\bin\rustc.exe').Path}else{'rustc.exe'}
    $null = New-Item -ItemType Directory -Force -Path build
    windres.exe -i Baddel.rc -O coff -o build\Baddel.res
    if($LASTEXITCODE){ throw 'Resource compiler failed' }
    $flags=@('--edition=2021','--target=x86_64-pc-windows-gnu','-C','opt-level=s','-C','panic=abort','-C','codegen-units=1','-C','lto=thin','-C','strip=symbols','-C','link-arg=build\Baddel.res','-C','link-arg=-static','--remap-path-prefix',"$PSScriptRoot=.")
    # The app has a DPI-aware manifest in Baddel.res. Omit MinGW's additional
    # generic default-manifest.o for this executable only.
    $flags+=@('-C','link-arg=-specs=link.specs')
    & $rustc @flags --crate-name baddel src\main.rs -o build\Baddel.exe
    if($LASTEXITCODE){throw 'Build failed'}
    if($Verify){
        & $rustc --edition=2021 --test src\main.rs -o build\Tests.exe
        if($LASTEXITCODE){throw 'Test build failed'}
        .\build\Tests.exe
        if($LASTEXITCODE){throw 'Unit checks failed'}
        & $rustc @flags --cfg probe --crate-name baddel_probe src\main.rs -o build\Probe.exe
        if($LASTEXITCODE){throw 'Probe build failed'}
    }
    Get-Item .\build\Baddel.exe | Select-Object Name,Length
} finally { Pop-Location }
