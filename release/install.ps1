# Puts Lidra in %LOCALAPPDATA%\Programs\lidra, or in the folder that LIDRA_TO names. It needs no administrator.
# docs/intent/systems/systems-design.md
# @spec SYS-040, SYS-046, SYS-047

# A function, so that all of it is read before any of it runs, and nothing is left in the person's session.
function Install-Lidra {
  $ErrorActionPreference = 'Stop'
  # Without this, Windows PowerShell spends most of the time drawing its progress.
  $ProgressPreference = 'SilentlyContinue'
  [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

  $from = if ($env:LIDRA_FROM) { $env:LIDRA_FROM.TrimEnd('/') } else { 'https://github.com/CoderCoco-Studios/lidra/releases' }
  $to = if ($env:LIDRA_TO) { $env:LIDRA_TO } else { Join-Path $env:LOCALAPPDATA 'Programs\lidra' }
  $file = 'lidra-windows-x64.zip'
  if (-not [Environment]::Is64BitOperatingSystem) { throw 'Lidra needs a Windows of 64 bits.' }
  if ($from -notmatch '^(https://|http://(127\.0\.0\.1|localhost):)') { throw "Lidra is fetched only from an https address, and $from is none." }

  New-Item -ItemType Directory -Force $to | Out-Null
  $beside = Join-Path $to ".lidra-install-$PID"
  New-Item -ItemType Directory -Force $beside | Out-Null
  try {
    $list = Join-Path $beside 'newest.txt'
    Invoke-WebRequest -UseBasicParsing "$from/latest/download/newest.txt" -OutFile $list
    $lines = @(Get-Content $list)
    if ($lines[0] -notmatch '^lidra (\d+\.\d+\.\d+)$') { throw "$from holds no release of Lidra." }
    $version = $Matches[1]
    $known = $lines | Where-Object { $_ -match "^[0-9a-f]{64}  $([regex]::Escape($file))$" } | ForEach-Object { $_.Substring(0, 64) }
    if (-not $known) { throw "Lidra $version has no download for this system." }
    Write-Host "Fetching Lidra $version"
    $packed = Join-Path $beside $file
    Invoke-WebRequest -UseBasicParsing "$from/download/v$version/$file" -OutFile $packed
    if ((Get-FileHash -Algorithm SHA256 $packed).Hash -ne $known) { throw "What came is not Lidra ${version}: its fingerprint differs. Nothing was installed." }
    Expand-Archive $packed (Join-Path $beside 'new')
    $new = Join-Path $beside 'new\lidra.exe'
    & $new version | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "Lidra $version does not start on this machine. Nothing was installed." }
    $own = Join-Path $to 'lidra.exe'
    $old = Join-Path $to 'lidra.old.exe'
    if (Test-Path $own) {
      # Windows does not let go of a program that runs, but it lets it be renamed.
      if (Test-Path $old) { Remove-Item -Force $old }
      Move-Item $own $old
    }
    try { Move-Item $new $own } catch {
      if (Test-Path $old) { Move-Item $old $own }
      throw
    }
  } finally {
    Remove-Item -Recurse -Force $beside
  }

  Write-Host "Lidra $version is in $to."
  # The person's own list, read as it is written, so that names such as %USERPROFILE% in it stay.
  $key = Get-Item 'HKCU:\Environment'
  $listed = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
  if (($listed -split ';') -notcontains $to) {
    $all = if ($listed) { $listed.TrimEnd(';') + ';' + $to } else { $to }
    Set-ItemProperty 'HKCU:\Environment' Path $all -Type ExpandString
    # Has Windows tell its programs, which setting any variable this way does.
    [Environment]::SetEnvironmentVariable('LIDRA_INSTALLED', '1', 'User')
    [Environment]::SetEnvironmentVariable('LIDRA_INSTALLED', $null, 'User')
  }
  if (($env:Path -split ';') -notcontains $to) { $env:Path += ";$to" }
  Write-Host 'Try it: lidra guide'
}

Install-Lidra
