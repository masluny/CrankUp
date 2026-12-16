param([switch]$Tests)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$out = Join-Path $PSScriptRoot 'out'
New-Item -ItemType Directory -Force $out | Out-Null
$programs86 = [Environment]::GetEnvironmentVariable('ProgramFiles(x86)')
$vswhere = Join-Path $programs86 'Microsoft Visual Studio\Installer\vswhere.exe'
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$vs) { throw 'Install Visual Studio with Desktop development with C++ (x64) and Windows SDK.' }
$dev = Join-Path $vs 'Common7\Tools\VsDevCmd.bat'
$vars = & $env:ComSpec /d /c "call ""$dev"" -arch=x64 -host_arch=x64 >nul && set"
foreach ($entry in $vars) {
    $pair = $entry.Split('=',2)
    if ($pair.Length -eq 2 -and $pair[0]) { [Environment]::SetEnvironmentVariable($pair[0],$pair[1],'Process') }
}
$argsCPP = @('/nologo','/std:c++17','/O2','/Ob2','/fp:precise','/MT','/EHsc','/utf-8','/W4','/DUNICODE','/D_UNICODE')
Push-Location $out
try {
    & cl @argsCPP /LD '..\src\asio_host.cpp' ole32.lib /link /OUT:CrankUpDSP.dll
    if ($LASTEXITCODE) { throw 'C++ DSP build failed.' }
    $sdk = Join-Path $programs86 'Reference Assemblies\Microsoft\Framework\.NETFramework\v4.8'
    $csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
    $refs = @('WindowsBase','PresentationCore','PresentationFramework','System.Xaml','System.Xml.Linq','System.Xml','System.Core','System','Microsoft.VisualBasic','mscorlib') | ForEach-Object { '/reference:'+(Join-Path $sdk ($_+'.dll')) }
    $views = @('Main','Theme','AudioSettings','PresetPicker','NamePrompt') | ForEach-Object { '/resource:..\src\'+$_+'.xaml,CrankUp.'+$_+'.xaml' }
    $catalog = '/resource:..\..\shared\catalog.xml,CrankUp.catalog.xml'
    $modelSources=@('..\src\Model.cs','..\src\FactoryPresets.cs')
    & $csc /nologo /noconfig /nostdlib+ /optimize+ /platform:x64 /target:winexe /codepage:65001 /out:CrankUp.exe /win32icon:..\src\CrankUp.ico /win32manifest:..\src\app.manifest @views $catalog @refs @modelSources '..\src\App.cs' '..\src\DialControl.cs'
    if ($LASTEXITCODE) { throw 'WPF application build failed.' }
    if ($Tests) {
        & cl @argsCPP '..\tests\audio_tests.cpp' ole32.lib user32.lib /Fe:AudioTests.exe
        if ($LASTEXITCODE) { throw 'Audio test build failed.' }
        & .\AudioTests.exe
        if ($LASTEXITCODE) { throw 'Audio tests failed.' }
        & cl @argsCPP '..\tests\rune_host_tests.cpp' ole32.lib user32.lib advapi32.lib /Fe:RuneHostTests.exe
        if ($LASTEXITCODE) { throw 'Rune host test build failed.' }
        & .\RuneHostTests.exe
        if ($LASTEXITCODE) { throw 'Rune host tests failed.' }
        & cl @argsCPP '..\..\engine\tests\effect_tests.cpp' /Fe:EffectTests.exe
        if ($LASTEXITCODE) { throw 'Effect test build failed.' }
        & .\EffectTests.exe
        if ($LASTEXITCODE) { throw 'Effect quality tests failed.' }
        & cl @argsCPP '..\..\engine\tests\pro_tests.cpp' /Fe:ProTests.exe
        if ($LASTEXITCODE) { throw '3.0 effect test build failed.' }
        & .\ProTests.exe
        if ($LASTEXITCODE) { throw '3.0 effect and tool tests failed.' }
        & $csc /nologo /noconfig /nostdlib+ /optimize+ /platform:x64 /target:exe /codepage:65001 /out:ModelTests.exe $catalog @refs @modelSources '..\tests\ModelTests.cs'
        if ($LASTEXITCODE) { throw 'Model test build failed.' }
        & .\ModelTests.exe
        if ($LASTEXITCODE) { throw 'Model tests failed.' }
        & .\ModelTests.exe --export-tones factory-tones.txt
        if ($LASTEXITCODE) { throw 'Factory catalog export failed.' }
        & cl @argsCPP '..\..\engine\tests\tone_probe.cpp' /Fe:ToneProbe.exe
        if ($LASTEXITCODE) { throw 'Factory render test build failed.' }
        & .\ToneProbe.exe factory-tones.txt factory-levels.csv
        if ($LASTEXITCODE) { throw 'Factory render check failed.' }
        $ui = Start-Process .\CrankUp.exe -ArgumentList '--ui-test ui-test.png' -PassThru -Wait -WindowStyle Hidden
        if ($ui.ExitCode) { throw 'UI test failed. See ui-test.png.log.' }
    }
} finally { Pop-Location }

