$ErrorActionPreference = 'Stop'
if (-not $env:MYLAUNCHER_UPDATE_PRIVATE_KEY) { throw 'Signing secret missing' }
$rsa = [System.Security.Cryptography.RSA]::Create()
try {
  $rsa.FromXmlString($env:MYLAUNCHER_UPDATE_PRIVATE_KEY)
  $expected = [xml](Get-Content updates/public-key.xml -Raw)
  $actual = [xml]($rsa.ToXmlString($false))
  if ($expected.RSAKeyValue.Modulus -ne $actual.RSAKeyValue.Modulus -or $expected.RSAKeyValue.Exponent -ne $actual.RSAKeyValue.Exponent) { throw 'Signing key mismatch' }
  $dir = 'update-assets'
  New-Item -ItemType Directory -Force $dir | Out-Null
  Copy-Item src-tauri/target/release/mylauncher.exe "$dir/mylauncher.exe"
  $file = Get-Item "$dir/mylauncher.exe"
  $delta = $null
  $previous = Join-Path $PWD 'previous-update'
  New-Item -ItemType Directory -Force $previous | Out-Null
  $version = (Get-Content package.json -Raw | ConvertFrom-Json).version
  $base = gh release list --limit 30 --json tagName,isDraft,isPrerelease | ConvertFrom-Json | Where-Object { -not $_.isDraft -and -not $_.isPrerelease -and $_.tagName -match '^v\d+\.\d+\.\d+
  if (Test-Path "$previous/mylauncher.exe") {
    python updates/delta.py create "$previous/mylauncher.exe" "$dir/mylauncher.exe" "$dir/update.mldelta"
    if ($LASTEXITCODE -ne 0) { throw 'Delta generation failed' }
    python updates/delta.py apply "$previous/mylauncher.exe" "$dir/update.mldelta" "$previous/verified.exe"
    if ($LASTEXITCODE -ne 0) { throw 'Delta verification failed' }
    if ((Get-FileHash "$previous/verified.exe").Hash -ne (Get-FileHash "$dir/mylauncher.exe").Hash) { throw 'Delta mismatch' }
    if ((Get-Item "$dir/update.mldelta").Length -lt $file.Length) {
      $delta = @{ file='update.mldelta'; base_version=$base.tagName.Substring(1); base_sha256=(Get-FileHash "$previous/mylauncher.exe").Hash.ToLowerInvariant(); sha256=(Get-FileHash "$dir/update.mldelta").Hash.ToLowerInvariant() }
    } else { Remove-Item "$dir/update.mldelta" }
  }
  $manifest = @{ delta = $delta; version = (Get-Content package.json -Raw | ConvertFrom-Json).version; sha256 = (Get-FileHash $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant(); size = $file.Length; file = 'mylauncher.exe'; schema = 2 } | ConvertTo-Json -Compress
  [IO.File]::WriteAllText("$PWD/$dir/manifest.json", $manifest, [Text.UTF8Encoding]::new($false))
  $bytes = [IO.File]::ReadAllBytes("$PWD/$dir/manifest.json")
  $sig = $rsa.SignData($bytes,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
  if (-not $rsa.VerifyData($bytes,$sig,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)) { throw 'Signature self-test failed' }
  [IO.File]::WriteAllBytes("$PWD/$dir/manifest.sig",$sig)
} finally { $rsa.Dispose() }
 -and [version]($_.tagName.Substring(1)) -lt [version]$version } | Sort-Object { [version]($_.tagName.Substring(1)) } -Descending | Select-Object -First 1
  if ($base) { gh release download $base.tagName --pattern mylauncher.exe --dir $previous }
  if ($LASTEXITCODE -eq 0) {
    python updates/delta.py create "$previous/mylauncher.exe" "$dir/mylauncher.exe" "$dir/update.mldelta"
    if ($LASTEXITCODE -ne 0) { throw 'Delta generation failed' }
    python updates/delta.py apply "$previous/mylauncher.exe" "$dir/update.mldelta" "$previous/verified.exe"
    if ($LASTEXITCODE -ne 0) { throw 'Delta verification failed' }
    if ((Get-FileHash "$previous/verified.exe").Hash -ne (Get-FileHash "$dir/mylauncher.exe").Hash) { throw 'Delta mismatch' }
    if ((Get-Item "$dir/update.mldelta").Length -lt $file.Length) {
      $delta = @{ file='update.mldelta'; base_version='0.3.0'; base_sha256=(Get-FileHash "$previous/mylauncher.exe").Hash.ToLowerInvariant(); sha256=(Get-FileHash "$dir/update.mldelta").Hash.ToLowerInvariant() }
    } else { Remove-Item "$dir/update.mldelta" }
  }
  $manifest = @{ delta = $delta; version = (Get-Content package.json -Raw | ConvertFrom-Json).version; sha256 = (Get-FileHash $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant(); size = $file.Length; file = 'mylauncher.exe'; schema = 2 } | ConvertTo-Json -Compress
  [IO.File]::WriteAllText("$PWD/$dir/manifest.json", $manifest, [Text.UTF8Encoding]::new($false))
  $bytes = [IO.File]::ReadAllBytes("$PWD/$dir/manifest.json")
  $sig = $rsa.SignData($bytes,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
  if (-not $rsa.VerifyData($bytes,$sig,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)) { throw 'Signature self-test failed' }
  [IO.File]::WriteAllBytes("$PWD/$dir/manifest.sig",$sig)
} finally { $rsa.Dispose() }
