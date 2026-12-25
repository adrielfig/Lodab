<#
.SYNOPSIS
  Builds the program, signs it with a certificate made on this PC, and puts it in dist\Lodab.exe.
.DESCRIPTION
  The certificate is created the first time. Its private key stays with your Windows user and
  cannot be exported. Other PCs do not know it, so there Windows still shows the usual warning.
.PARAMETER Trust
  Also makes your Windows user trust the certificate. Windows asks for confirmation.
.EXAMPLE
  .\scripts\build.ps1
#>
param([string]$Subject = 'CN=Lodab (self-signed)', [switch]$Trust)
$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$program = Join-Path $root 'dist\Lodab.exe'

cargo build --release --manifest-path "$root\Cargo.toml"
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

New-Item -ItemType Directory -Force (Split-Path $program) | Out-Null
try { Copy-Item "$root\target\release\lodab.exe" $program -Force }
catch { throw "Could not write $program. If Lodab is running, exit it first." }

$signature = Set-AuthenticodeSignature -FilePath $program -Certificate $cert -HashAlgorithm SHA256
if ($signature.SignerCertificate.Thumbprint -ne $cert.Thumbprint -or $signature.Status -in 'HashMismatch', 'NotSigned') {
    throw "Signing failed: $($signature.StatusMessage)"
}
Write-Host "Ready: $program, signed by $($cert.Subject)"
