# Installs the Kairos agent on Windows, or replaces it with the newest version. It needs no administrator.
#
#   irm https://github.com/Lyraeth/kairos/releases/latest/download/install.ps1 | iex

# A block of its own, so nothing here changes the terminal it runs in...
& {
    $ErrorActionPreference = 'Stop'
    # Windows PowerShell downloads many times slower while it draws its progress bar...
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $source = if ($env:KAIROS_DOWNLOAD) { $env:KAIROS_DOWNLOAD } else { 'https://github.com/Lyraeth/kairos/releases/latest/download' }
    $folder = Join-Path $env:LOCALAPPDATA 'Programs\Kairos'
    $kairos = Join-Path $folder 'kairos.exe'
    $programs = 'kairos.exe', 'kairos-background.exe'
    $download = Join-Path ([IO.Path]::GetTempPath()) "kairos-$([Guid]::NewGuid())"

    New-Item -ItemType Directory -Force $folder, $download | Out-Null
    try {
        Write-Host 'Downloading Kairos...'
        $archive = Join-Path $download 'kairos-windows.zip'
        Invoke-WebRequest -UseBasicParsing "$source/kairos-windows.zip" -OutFile $archive
        Invoke-WebRequest -UseBasicParsing "$source/kairos-windows.zip.sha256" -OutFile "$archive.sha256"

        $expected = (Get-Content "$archive.sha256" -Raw).Trim()
        if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $expected) {
            throw 'The download is damaged, so nothing was installed. Try again.'
        }
        Expand-Archive $archive (Join-Path $download 'new')

        $isRunning = [bool](Get-Process 'kairos-background' -ErrorAction SilentlyContinue)
        if ($isRunning) {
            & $kairos stop | Out-Null
            if ($LASTEXITCODE -ne 0) { throw 'The running agent did not stop, so nothing was installed.' }
        }

        foreach ($program in $programs) {
            $current = Join-Path $folder $program
            # Windows lets a running program be renamed, but not replaced. That includes `kairos update` itself...
            Remove-Item "$current.*.old" -ErrorAction SilentlyContinue
            if (Test-Path $current) { Move-Item $current "$current.$([Guid]::NewGuid()).old" }
            Move-Item (Join-Path $download "new\$program") $current
        }
    }
    finally {
        Remove-Item $download -Recurse -Force -ErrorAction SilentlyContinue
    }

    # Read and written as it is, or entries such as %USERPROFILE%\bin would lose their variable...
    $settings = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
    $path = [string]$settings.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    if (($path -split ';') -notcontains $folder) {
        $settings.SetValue('Path', "$($path.TrimEnd(';'));$folder".TrimStart(';'), 'ExpandString')
        # Changing any variable this way tells Windows to read them all again...
        [Environment]::SetEnvironmentVariable('KairosInstaller', $null, 'User')
    }
    $settings.Dispose()
    # Other terminals notice when they are opened again...
    if (($env:Path -split ';') -notcontains $folder) { $env:Path = "$env:Path;$folder" }

    if ($isRunning) {
        & $kairos start
        if ($LASTEXITCODE -ne 0) { throw 'Kairos is installed, but the agent did not start again. Run `kairos start`.' }
    }
    else {
        Write-Host 'Kairos is installed. Join a room with `kairos join <server> <code>`, then run `kairos start`.'
    }
}
