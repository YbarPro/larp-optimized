<#
.SYNOPSIS
Collect GPU telemetry from NVIDIA-SMI without launching or modifying an application.
.DESCRIPTION
Windows PowerShell 5.1+; NVIDIA driver required. Produces a CSV of whole-device
samples, not application FPS or frame times. Use on a trusted 3D workload.
The output contains timestamps and GPU metrics; review before sharing.
.EXAMPLE
.\Collect-GpuSamples.ps1 -OutputPath .\baseline.csv -DurationSeconds 300
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)]
    [string]$OutputPath,
    [ValidateRange(1,3600)]
    [int]$DurationSeconds = 300,
    [ValidateRange(1,60)]
    [int]$IntervalSeconds = 1,
    [ValidateRange(0,63)]
    [int]$GpuIndex = 0
)
$ErrorActionPreference = 'Stop'
$smi = (Get-Command nvidia-smi.exe -CommandType Application -ErrorAction Stop).Source
$fields = @(
    'timestamp', 'temperature.gpu', 'fan.speed', 'pstate',
    'utilization.gpu', 'memory.used', 'memory.total',
    'clocks.gr', 'clocks.mem', 'power.draw', 'power.limit',
    'pcie.link.gen.current', 'pcie.link.width.current'
) -join ','
$path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputPath)
if (Test-Path -LiteralPath $path) {
    throw "Output already exists: $path"
}
if (-not (Test-Path -LiteralPath (Split-Path -Parent $path) -PathType Container)) {
    throw 'Output parent directory must exist.'
}
$queryArgs = @('-i', "$GpuIndex", "--query-gpu=$fields")
# Check query support before creating the output file.
$probe = @(& $smi @queryArgs '--format=csv,nounits' 2>&1)
if ($LASTEXITCODE -ne 0 -or $probe.Count -ne 2) {
    throw "NVIDIA-SMI query failed: $($probe -join ' ')"
}
$header = [string]$probe[0]
if (($header -split ',').Count -ne 13) {
    throw 'Unexpected CSV header from NVIDIA-SMI.'
}
$stream = New-Object System.IO.FileStream($path, [System.IO.FileMode]::CreateNew, [System.IO.FileAccess]::Write, [System.IO.FileShare]::Read)
$writer = $null
$timer = [System.Diagnostics.Stopwatch]::StartNew()
$written = 0
try {
    $writer = New-Object System.IO.StreamWriter($stream)
    $writer.AutoFlush = $true
    $writer.WriteLine("elapsed_ms,$header")
    while ($timer.Elapsed.TotalSeconds -lt $DurationSeconds) {
        $elapsed = $timer.ElapsedMilliseconds
        $sample = @(& $smi @queryArgs '--format=csv,noheader,nounits' 2>&1)
        if ($LASTEXITCODE -ne 0 -or $sample.Count -ne 1) {
            throw "NVIDIA-SMI sampling failed: $($sample -join ' ')"
        }
        $row = [string]$sample[0]
        if (($row -split ',').Count -ne 13) {
            throw 'Unexpected CSV row from NVIDIA-SMI.'
        }
        $writer.WriteLine("$elapsed,$row")
        $written++
        $remaining = ($DurationSeconds * 1000) - $timer.ElapsedMilliseconds
        $delay = [Math]::Min($remaining, ($elapsed + $IntervalSeconds * 1000) - $timer.ElapsedMilliseconds)
        if ($delay -gt 0) { Start-Sleep -Milliseconds ([int]$delay) }
    }
} finally {
    if ($null -ne $writer) { $writer.Dispose() } else { $stream.Dispose() }
}
Write-Host "Collected $written samples in $path"
