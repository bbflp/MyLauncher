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
  $manifest = @{ version = (Get-Content package.json -Raw | ConvertFrom-Json).version; sha256 = (Get-FileHash $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant(); size = $file.Length; file = 'mylauncher.exe'; schema = 1 } | ConvertTo-Json -Compress
  [IO.File]::WriteAllText("$PWD/$dir/manifest.json", $manifest, [Text.UTF8Encoding]::new($false))
  $bytes = [IO.File]::ReadAllBytes("$PWD/$dir/manifest.json")
  $sig = $rsa.SignData($bytes,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
  if (-not $rsa.VerifyData($bytes,$sig,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)) { throw 'Signature self-test failed' }
  [IO.File]::WriteAllBytes("$PWD/$dir/manifest.sig",$sig)
} finally { $rsa.Dispose() }
