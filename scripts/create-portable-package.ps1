$ErrorActionPreference = "Stop"

$projectRoot = Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..")
$releaseDir = Join-Path $projectRoot "src-tauri\target\release"
$distDir = Join-Path $projectRoot "dist-portable"
$packageName = "Personal Video Knowledge Library-0.1.0-windows-x64"
$stageDir = Join-Path $distDir $packageName
$zipPath = Join-Path $distDir "$packageName.zip"

function Assert-InProject([string] $Path) {
    $fullPath = [System.IO.Path]::GetFullPath($Path)
    if (-not $fullPath.StartsWith($projectRoot.Path, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "Refusing path outside workspace: $fullPath"
    }
}

Assert-InProject $distDir
Assert-InProject $stageDir
Assert-InProject $zipPath

function Get-RunningProcessInPath([string] $Path) {
    $fullPath = [System.IO.Path]::GetFullPath($Path)
    Get-Process | Where-Object {
        $_.Path -and $_.Path.StartsWith($fullPath, [System.StringComparison]::OrdinalIgnoreCase)
    } | Select-Object Id, ProcessName, Path
}

$runningPortableProcesses = @(
    Get-RunningProcessInPath $stageDir
)

if ($runningPortableProcesses.Count -gt 0) {
    $processList = $runningPortableProcesses | Format-Table -AutoSize | Out-String
    throw "Close running portable app processes before packaging:`n$processList"
}

$requiredFiles = @(
    "vibe-video-transcript-manager.exe",
    "ffmpeg.exe",
    "whisper-whisper-cli.exe",
    "models\whisper\ggml-large-v3.bin"
)

foreach ($relativePath in $requiredFiles) {
    $path = Join-Path $releaseDir $relativePath
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "Missing release file: $path"
    }
}

if (-not (Test-Path -LiteralPath (Join-Path $releaseDir "binaries") -PathType Container)) {
    throw "Missing release DLL directory: $(Join-Path $releaseDir "binaries")"
}

if (Test-Path -LiteralPath $stageDir) {
    Remove-Item -LiteralPath $stageDir -Recurse -Force
}

if (Test-Path -LiteralPath $zipPath) {
    Remove-Item -LiteralPath $zipPath -Force
}

New-Item -ItemType Directory -Path $stageDir | Out-Null
New-Item -ItemType Directory -Path (Join-Path $stageDir "binaries") | Out-Null
New-Item -ItemType Directory -Path (Join-Path $stageDir "models\whisper") | Out-Null

Copy-Item -LiteralPath (Join-Path $releaseDir "vibe-video-transcript-manager.exe") -Destination $stageDir
Copy-Item -LiteralPath (Join-Path $releaseDir "ffmpeg.exe") -Destination $stageDir
Copy-Item -LiteralPath (Join-Path $releaseDir "whisper-whisper-cli.exe") -Destination $stageDir
Copy-Item -Path (Join-Path $releaseDir "binaries\*.dll") -Destination (Join-Path $stageDir "binaries")
Copy-Item -LiteralPath (Join-Path $releaseDir "models\whisper\ggml-large-v3.bin") -Destination (Join-Path $stageDir "models\whisper")

@(
    "Personal Video Knowledge Library portable build",
    "",
    "Run: vibe-video-transcript-manager.exe",
    "",
    "Keep this folder structure intact:",
    "- ffmpeg.exe",
    "- whisper-whisper-cli.exe",
    "- binaries\*.dll",
    "- models\whisper\ggml-large-v3.bin",
    "",
    "Requires Microsoft Edge WebView2 Runtime on the target Windows machine."
) | Set-Content -LiteralPath (Join-Path $stageDir "README_RUN.txt") -Encoding UTF8

Push-Location $distDir
try {
    tar.exe -a -cf "$packageName.zip" $packageName
} finally {
    Pop-Location
}

Get-Item -LiteralPath $zipPath
