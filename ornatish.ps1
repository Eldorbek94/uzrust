# uzrust'ni Windows'ga o'rnatadi (Rust shart emas). PowerShell'da:
#   irm https://raw.githubusercontent.com/Eldorbek94/uzrust/main/ornatish.ps1 | iex
$ErrorActionPreference = "Stop"
$papka = Join-Path $env:LOCALAPPDATA "uzrust"
$zip = Join-Path $env:TEMP "uzrust-windows-x86_64.zip"
$url = "https://github.com/Eldorbek94/uzrust/releases/latest/download/uzrust-windows-x86_64.zip"

Write-Host "Yuklanmoqda: $url"
Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing
New-Item -ItemType Directory -Force $papka | Out-Null
Expand-Archive -Path $zip -DestinationPath $papka -Force
Remove-Item $zip

# Foydalanuvchi PATH'iga qo'shish (agar yo'q bo'lsa)
$yol = [Environment]::GetEnvironmentVariable("Path", "User")
if (-not $yol) { $yol = "" }
if (($yol -split ";") -notcontains $papka) {
    [Environment]::SetEnvironmentVariable("Path", ($yol.TrimEnd(";") + ";" + $papka).TrimStart(";"), "User")
}
$env:Path = "$env:Path;$papka"

Write-Host ""
Write-Host "uzrust o'rnatildi: $papka\uzrust.exe" -ForegroundColor Green
& (Join-Path $papka "uzrust.exe") versiya
Write-Host "Yangi PowerShell oynasini oching va sinab ko'ring:  uzrust muloqot"
