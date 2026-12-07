# COPE's build step. It builds the Gate, COPE's main program, and puts it where the install looks for it.
#
# Run it in a terminal opened in this folder, the folder you cloned:
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1
#
# It needs Rust, and a connection to the internet the first time, because cargo fetches the pieces the Gate is built
# from. It writes in two places and no other: the Gate's build folder, 'gate\target', and the folder 'bin'.
#
#   1. Where cargo cannot be run, it writes nothing, says that Rust is needed, and ends with 1.
#   2. It builds the Gate for release. Where the build fails, a Gate already in 'bin' is left as it was, and it ends
#      with 1.
#   3. It copies the Gate it built to 'bin\cope-gate.exe', the place 'tools\install\install.json' gives for the
#      piece named 'gate'. No other program the build makes is copied.
#   4. It asks that Gate for its version and prints the line.
#   5. It says what to do next, and ends with 0.

$ErrorActionPreference = 'Stop'

$top = Split-Path -Parent $MyInvocation.MyCommand.Path
$manifest = Join-Path $top 'gate\Cargo.toml'
$target = Join-Path $top 'gate\target'
$built = Join-Path $target 'release\cope-gate.exe'
$bin = Join-Path $top 'bin'
$gate = Join-Path $bin 'cope-gate.exe'

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host 'COPE is not built: Rust is needed to build it, and its program cargo was not found.'
    Write-Host 'Install Rust from https://rustup.rs/ , open a new terminal, and run this build step again.'
    Write-Host 'Nothing was written.'
    exit 1
}

Write-Host 'Building the Gate. The first time, this takes a few minutes.'
& cargo build --release --manifest-path $manifest --target-dir $target
if ($LASTEXITCODE -ne 0) {
    Write-Host "COPE is not built: the build of the Gate ended with code $LASTEXITCODE. What cargo printed above says why."
    Write-Host "Nothing was changed in the folder 'bin'."
    exit 1
}
if (-not (Test-Path -LiteralPath $built -PathType Leaf)) {
    Write-Host "COPE is not built: the build ended with code 0 and made no Gate at $built"
    Write-Host "Nothing was changed in the folder 'bin'."
    exit 1
}

try {
    if (-not (Test-Path -LiteralPath $bin -PathType Container)) {
        New-Item -ItemType Directory -Path $bin | Out-Null
    }
    Copy-Item -LiteralPath $built -Destination $gate -Force
} catch {
    Write-Host "COPE is not built: the Gate was built, and could not be put at $gate"
    Write-Host "Windows said: $($_.Exception.Message)"
    Write-Host 'A Gate that is running cannot be replaced. Close every Claude Code session and run this build step again.'
    exit 1
}

$version = & $gate version
if ($LASTEXITCODE -ne 0) {
    Write-Host "The Gate was put at $gate, and did not answer when asked for its version."
    exit 1
}
Write-Host "The Gate is built: $version"
Write-Host "It is at $gate"
Write-Host 'Next: open this folder in Claude Code. Claude will ask whether to install COPE.'
exit 0
