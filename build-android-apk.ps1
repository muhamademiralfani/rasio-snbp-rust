# Script Build APK Android untuk RasioSNBP (100% Rust / Dioxus 0.7)
# Jalankan dari PowerShell di dalam folder rasio-snbp-rust:
#   powershell -ExecutionPolicy Bypass -File .\build-android-apk.ps1

$ErrorActionPreference = "Stop"

Write-Host "=== RasioSNBP Android APK Builder ===" -ForegroundColor Cyan

# 1. Auto-detect JAVA_HOME (Android Studio JBR) jika belum disetel
if (-not $env:JAVA_HOME) {
    $candidates = @(
        "C:\Program Files\Android\Android Studio\jbr",
        "C:\Program Files\Android\Android Studio\jre"
    )
    foreach ($p in $candidates) {
        if (Test-Path $p) {
            $env:JAVA_HOME = $p
            Write-Host "[OK] Auto-detected JAVA_HOME = $p" -ForegroundColor Green
            break
        }
    }
}

# 2. Auto-detect ANDROID_HOME jika belum disetel
if (-not $env:ANDROID_HOME) {
    $sdkDefault = Join-Path $env:LOCALAPPDATA "Android\Sdk"
    if (Test-Path $sdkDefault) {
        $env:ANDROID_HOME = $sdkDefault
        Write-Host "[OK] Auto-detected ANDROID_HOME = $sdkDefault" -ForegroundColor Green
    }
}

# 3. Auto-detect NDK_HOME / ANDROID_NDK_HOME jika belum disetel
if (-not $env:ANDROID_NDK_HOME -and $env:ANDROID_HOME) {
    $ndkRoot = Join-Path $env:ANDROID_HOME "ndk"
    if (Test-Path $ndkRoot) {
        $latestNdk = Get-ChildItem $ndkRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1
        if ($latestNdk) {
            $env:ANDROID_NDK_HOME = $latestNdk.FullName
            $env:NDK_HOME = $latestNdk.FullName
            Write-Host "[OK] Auto-detected ANDROID_NDK_HOME = $($latestNdk.FullName)" -ForegroundColor Green
        }
    }
} elseif ($env:ANDROID_NDK_HOME -and -not $env:NDK_HOME) {
    $env:NDK_HOME = $env:ANDROID_NDK_HOME
}

# Validasi prasyarat
$missing = @()
if (-not $env:JAVA_HOME) { $missing += "JAVA_HOME (JDK 17 / Android Studio JBR)" }
if (-not $env:ANDROID_HOME) { $missing += "ANDROID_HOME (Android SDK)" }
if (-not $env:ANDROID_NDK_HOME) { $missing += "ANDROID_NDK_HOME (Android NDK via SDK Manager -> SDK Tools -> NDK Side by side)" }

if ($missing.Count -gt 0) {
    Write-Host "`n[BELUM LENGKAP] Prasyarat Android belum ditemukan:" -ForegroundColor Yellow
    $missing | ForEach-Object { Write-Host "  - $_" -ForegroundColor Yellow }
    Write-Host "`nPasang Android Studio (https://developer.android.com/studio), buka SDK Manager -> SDK Tools -> centang 'NDK (Side by side)' & 'Android SDK Command-line Tools', lalu jalankan ulang script ini." -ForegroundColor White
    exit 1
}

# Tambahkan platform-tools ke PATH
$env:PATH = "$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:PATH"

# 4. Pastikan target Rust untuk Tablet Android (ARM64) terpasang
Write-Host "`n[1/2] Memastikan target Rust Android (aarch64-linux-android) terpasang..." -ForegroundColor Cyan
rustup target add aarch64-linux-android

# 5. Build Release APK menggunakan Dioxus CLI
Write-Host "`n[2/2] Membangun file .apk untuk Tablet Android..." -ForegroundColor Cyan
dx bundle --platform android --release --no-default-features --features mobile

Write-Host "`n=== SELESAI ===" -ForegroundColor Green
Write-Host "Cari file .apk di dalam folder target\dx\rasio-snbp-rust\release\android\app\app\build\outputs\apk\" -ForegroundColor Green
Get-ChildItem -Path ".\target" -Filter "*.apk" -Recurse -ErrorAction SilentlyContinue | ForEach-Object {
    Write-Host "  APK siap install: $($_.FullName)" -ForegroundColor Cyan
}
