<#
.SYNOPSIS
  Builds the program for x64, x86 and ARM64, signs it with a certificate made on this PC, and puts it in dist.
.DESCRIPTION
  Needs the three Rust targets below (rustup target add) and the ARM64 build tools of Visual Studio.
  The certificate is created the first time. Its private key stays with your Windows user and
  cannot be exported. Other PCs do not know it, so there Windows still shows the usual warning.
  A release needs all the files it makes: Lodab updates itself with what latest.json says.
.PARAMETER Trust
  Also makes your Windows user trust the certificate. Windows asks for confirmation.
.EXAMPLE
  .\scripts\build.ps1
#>
param([string]$Subject = 'CN=Lodab (self-signed)', [switch]$Trust)
$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$dist = Join-Path $root 'dist'
$programs = [ordered]@{
    'x86_64-pc-windows-msvc'  = 'Lodab.exe'
    'i686-pc-windows-msvc'    = 'Lodab-x86.exe'
    'aarch64-pc-windows-msvc' = 'Lodab-arm64.exe'
}

cargo build --release --manifest-path "$root\Cargo.toml" ($programs.Keys | ForEach-Object { '--target', $_ })
if ($LASTEXITCODE -ne 0) { throw 'The build failed. If Lodab is running from the target folder, exit it first.' }

$cert = Get-ChildItem Cert:\CurrentUser\My |
    Where-Object { $_.Subject -eq $Subject -and $_.HasPrivateKey -and $_.NotAfter -gt (Get-Date).AddDays(30) } |
    Sort-Object NotAfter | Select-Object -Last 1
if (-not $cert) {
    $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $Subject -FriendlyName 'Lodab' `
        -CertStoreLocation Cert:\CurrentUser\My -KeyAlgorithm RSA -KeyLength 3072 -HashAlgorithm SHA256 `
        -KeyExportPolicy NonExportable -NotAfter (Get-Date).AddYears(10)
    Write-Host "Certificate created: $($cert.Thumbprint)"
}

if ($Trust) {
    # Only the public part goes to the trusted authorities of this user.
    $public = [Security.Cryptography.X509Certificates.X509Certificate2]::new($cert.RawData)
    $store = [Security.Cryptography.X509Certificates.X509Store]::new('Root', 'CurrentUser')
    $store.Open('ReadWrite')
    try { $store.Add($public) } finally { $store.Close() }
}

New-Item -ItemType Directory -Force $dist | Out-Null
$hashes = [ordered]@{}
foreach ($target in $programs.Keys) {
    $program = Join-Path $dist $programs[$target]
    try { Copy-Item "$root\target\$target\release\lodab.exe" $program -Force }
    catch { throw "Could not write $program. If Lodab is running, exit it first." }

    $signature = Set-AuthenticodeSignature -FilePath $program -Certificate $cert -HashAlgorithm SHA256
    if ($signature.SignerCertificate.Thumbprint -ne $cert.Thumbprint -or $signature.Status -in 'HashMismatch', 'NotSigned') {
        throw "Signing failed: $($signature.StatusMessage)"
    }
    $hashes[$programs[$target]] = (Get-FileHash $program).Hash.ToLower()
    Write-Host "Ready: $program, signed by $($cert.Subject)"
}

$version = (Get-Item (Join-Path $dist 'Lodab.exe')).VersionInfo.ProductVersion
[ordered]@{ version = $version; sha256 = $hashes } | ConvertTo-Json | Set-Content (Join-Path $dist 'latest.json')
