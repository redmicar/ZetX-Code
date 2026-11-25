[CmdletBinding()]
param(
    [string]$OutputPath,
    [switch]$Force,
    [string]$DownloadUrl
)

$ErrorActionPreference = "Stop"
if (-not $OutputPath) {
    $OutputPath = Join-Path $PSScriptRoot "ZetXInstaller.exe"
}
$existingInstaller = Get-Item -LiteralPath $OutputPath -ErrorAction SilentlyContinue
if ($existingInstaller -and -not $Force) {
    if ($existingInstaller.Length -ge 20KB) {
        throw "The existing installer bootstrapper is $($existingInstaller.Length) bytes; the 20 KB limit was exceeded."
    }
    Write-Output "Using existing $OutputPath ($($existingInstaller.Length) bytes). Pass -Force to rebuild it."
    exit 0
}
$compilerTempDirectory = $PSScriptRoot
$compiler = Join-Path $env:WINDIR "Microsoft.NET\Framework64\v4.0.30319\csc.exe"
if (-not (Test-Path -LiteralPath $compiler)) {
    throw "The .NET Framework C# compiler was not found at $compiler."
}

$sourcePath = Join-Path $PSScriptRoot "ZetXInstaller.cs"
$generatedSourcePath = $null
if ($DownloadUrl) {
    $generatedSourcePath = Join-Path $PSScriptRoot ".ZetXInstaller.generated.cs"
    $source = Get-Content -Raw -LiteralPath $sourcePath
    $source.Replace("https://github.com/OWNER/REPOSITORY/releases/latest/download/ZetX-x86_64.exe", $DownloadUrl) |
        Set-Content -LiteralPath $generatedSourcePath -Encoding utf8NoBOM
    $sourcePath = $generatedSourcePath
}

$compilerCommand = "set TEMP=$compilerTempDirectory&&set TMP=$compilerTempDirectory&&$compiler /nologo /target:winexe /optimize+ /out:$OutputPath /reference:System.dll /reference:System.Windows.Forms.dll $sourcePath"
$compilerProcess = Start-Process -FilePath cmd.exe -ArgumentList @("/d", "/c", $compilerCommand) -Wait -PassThru -NoNewWindow
if ($generatedSourcePath) {
    Remove-Item -LiteralPath $generatedSourcePath -Force -ErrorAction SilentlyContinue
}
if ($compilerProcess.ExitCode -ne 0) {
    throw "The ZetX installer bootstrapper failed to compile."
}

$bytes = [System.IO.File]::ReadAllBytes($OutputPath)
$peHeaderOffset = [BitConverter]::ToInt32($bytes, 0x3c)
$optionalHeaderOffset = $peHeaderOffset + 24
$subsystemOffset = $optionalHeaderOffset + 68
if ([BitConverter]::ToUInt16($bytes, $subsystemOffset) -eq 3) {
    $bytes[$subsystemOffset] = 2
    $bytes[$subsystemOffset + 1] = 0
    [System.IO.File]::WriteAllBytes($OutputPath, $bytes)
}

$size = (Get-Item -LiteralPath $OutputPath).Length
if ($size -ge 20KB) {
    throw "The installer bootstrapper is $size bytes; the 20 KB limit was exceeded."
}

Write-Output "Created $OutputPath ($size bytes)"
