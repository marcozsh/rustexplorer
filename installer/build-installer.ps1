param(
    [string]$Version,
    [switch]$SkipBuild,
    [string]$IsccPath,
    [string]$SignTool,
    [string]$CertificatePath,
    [string]$CertificatePassword,
    [string]$TimestampServer = "http://timestamp.digicert.com"
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$issPath = Join-Path $PSScriptRoot "RustExplorer.iss"

if (-not $Version) {
    $cargoToml = Get-Content (Join-Path $repoRoot "Cargo.toml") -Raw
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        $Version = "0.1.0"
    }
}

# Embed the same version in the executable that the installer reports.
$env:RUSTEXPLORER_VERSION = $Version

if (-not $IsccPath -and $env:RUSTEXPLORER_ISCC) { $IsccPath = $env:RUSTEXPLORER_ISCC }
if (-not $SignTool -and $env:RUSTEXPLORER_SIGNTOOL) { $SignTool = $env:RUSTEXPLORER_SIGNTOOL }
if (-not $CertificatePath -and $env:RUSTEXPLORER_CERT_PATH) { $CertificatePath = $env:RUSTEXPLORER_CERT_PATH }
if (-not $CertificatePassword -and $env:RUSTEXPLORER_CERT_PASSWORD) { $CertificatePassword = $env:RUSTEXPLORER_CERT_PASSWORD }

if (-not $IsccPath) {
    $isccCommand = Get-Command iscc.exe -ErrorAction SilentlyContinue
    if ($isccCommand) { $IsccPath = $isccCommand.Source }
}
if (-not $IsccPath) {
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
        (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
    )
    $IsccPath = $candidates | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
}
if (-not $IsccPath -or -not (Test-Path -LiteralPath $IsccPath)) {
    throw "Inno Setup compiler (ISCC.exe) not found. Install Inno Setup 6 or pass -IsccPath / set RUSTEXPLORER_ISCC."
}

if ($CertificatePath) {
    if (-not (Test-Path -LiteralPath $CertificatePath)) {
        throw "Signing certificate not found: $CertificatePath"
    }
    if (-not $SignTool) {
        $signtoolCommand = Get-Command signtool.exe -ErrorAction SilentlyContinue
        if ($signtoolCommand) { $SignTool = $signtoolCommand.Source }
    }
    if (-not $SignTool -and (Test-Path -LiteralPath "${env:ProgramFiles(x86)}\Windows Kits\10\bin")) {
        $SignTool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue |
            Sort-Object FullName -Descending |
            Select-Object -First 1 -ExpandProperty FullName
    }
    if (-not $SignTool -or -not (Test-Path -LiteralPath $SignTool)) {
        throw "signtool.exe not found. Pass -SignTool or install the Windows SDK."
    }
}

function Invoke-CodeSign([string]$Path) {
    if (-not $CertificatePath) { return }
    $signArgs = @("sign", "/fd", "sha256", "/f", $CertificatePath)
    if ($CertificatePassword) { $signArgs += @("/p", $CertificatePassword) }
    if ($TimestampServer) { $signArgs += @("/tr", $TimestampServer, "/td", "sha256") }
    $signArgs += $Path
    & $SignTool @signArgs
    if ($LASTEXITCODE -ne 0) { throw "signtool failed for $Path (exit code $LASTEXITCODE)" }
}

function Get-Sha256([string]$Path) {
    $stream = [System.IO.File]::OpenRead($Path)
    try {
        $sha = [System.Security.Cryptography.SHA256]::Create()
        try {
            return ([BitConverter]::ToString($sha.ComputeHash($stream))).Replace("-", "").ToLowerInvariant()
        } finally { $sha.Dispose() }
    } finally { $stream.Dispose() }
}

Push-Location $repoRoot
try {
    if (-not $SkipBuild) {
        & cargo build --release -p rustexplorer
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit code $LASTEXITCODE)" }
    }

    $exePath = Join-Path $repoRoot "target\release\rustexplorer.exe"
    if (-not (Test-Path -LiteralPath $exePath)) {
        throw "Release executable not found: $exePath. Run without -SkipBuild first."
    }

    Invoke-CodeSign $exePath

    & $IsccPath "/DAppVersion=$Version" $issPath
    if ($LASTEXITCODE -ne 0) { throw "ISCC failed (exit code $LASTEXITCODE)" }

    $installerPath = Join-Path $repoRoot "target\installer\RustExplorer-Setup.exe"
    if (-not (Test-Path -LiteralPath $installerPath)) {
        throw "Installer was not produced at $installerPath"
    }

    Invoke-CodeSign $installerPath

    $exeHash = Get-Sha256 $exePath
    $installerHash = Get-Sha256 $installerPath
    $sumsPath = Join-Path $repoRoot "target\installer\SHA256SUMS.txt"
    @(
        "$exeHash  rustexplorer.exe"
        "$installerHash  RustExplorer-Setup.exe"
    ) | Set-Content -Path $sumsPath -Encoding ASCII

    $sizeMb = [math]::Round((Get-Item -LiteralPath $installerPath).Length / 1MB, 1)
    Write-Host "Installer : $installerPath"
    Write-Host "Version   : $Version"
    Write-Host "Size      : $sizeMb MB"
    Write-Host "SHA256    : $installerHash"
    if (-not $CertificatePath) {
        Write-Host "Signing   : skipped (unsigned; pass -CertificatePath to sign)"
    }
} finally {
    Pop-Location
}
