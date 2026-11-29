[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateRange(1, 2147483647)]
    [int]$ProcessId,

    [ValidateRange(0, 86400)]
    [int]$SettleSeconds = 120,

    [ValidateRange(60, 86400)]
    [int]$SampleSeconds = 60,

    [ValidateRange(1, 60)]
    [int]$SampleIntervalSeconds = 1,

    [ValidatePattern('^[A-Za-z0-9._-]+$')]
    [string]$RunLabel = ("launch-" + (Get-Date -Format "yyyyMMdd-HHmmss")),

    [string]$OutputDirectory = (Join-Path $env:TEMP "SAKUTEI-performance")
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$script:CounterClass = "Win32_PerfFormattedData_PerfProc_Process"
$logicalProcessors = [int](Get-CimInstance -ClassName Win32_ComputerSystem).NumberOfLogicalProcessors
if ($logicalProcessors -lt 1) {
    throw "Windows did not report a valid logical processor count."
}

function Get-ProcessCounterSnapshot {
    param([Parameter(Mandatory = $true)][int]$TargetPid)

    # IDProcess is the identity key. Never choose a Process instance by name:
    # Windows may expose duplicate names such as sakutei and sakutei#1.
    $instances = @(
        Get-CimInstance -Namespace "root/cimv2" -ClassName $script:CounterClass -Filter "IDProcess = $TargetPid"
    )

    if ($instances.Count -gt 1) {
        throw "Performance counters returned multiple instances for PID $TargetPid."
    }
    if ($instances.Count -eq 0) {
        return $null
    }

    return $instances[0]
}

function Get-Distribution {
    param(
        [Parameter(Mandatory = $true)][double[]]$Values,
        [Parameter(Mandatory = $true)][double]$Percentile
    )

    $ordered = @($Values | Sort-Object)
    if ($ordered.Count -eq 0) {
        throw "Cannot calculate statistics for an empty sample set."
    }

    # Linear interpolation on the ordered sample set.
    $position = ($ordered.Count - 1) * ($Percentile / 100.0)
    $lowerIndex = [int][math]::Floor($position)
    $upperIndex = [int][math]::Ceiling($position)
    if ($lowerIndex -eq $upperIndex) {
        return [double]$ordered[$lowerIndex]
    }

    $fraction = $position - $lowerIndex
    return ([double]$ordered[$lowerIndex] * (1.0 - $fraction)) + ([double]$ordered[$upperIndex] * $fraction)
}

function Get-MetricSummary {
    param([Parameter(Mandatory = $true)][double[]]$Values)

    return [pscustomobject]@{
        P50 = [math]::Round((Get-Distribution -Values $Values -Percentile 50), 3)
        P95 = [math]::Round((Get-Distribution -Values $Values -Percentile 95), 3)
        Maximum = [math]::Round((($Values | Measure-Object -Maximum).Maximum), 3)
        Average = [math]::Round((($Values | Measure-Object -Average).Average), 3)
    }
}

$processInfo = Get-CimInstance -ClassName Win32_Process -Filter "ProcessId = $ProcessId"
if ($null -eq $processInfo) {
    throw "PID $ProcessId does not exist. Start SAKUTEI and pass its actual PID."
}

$process = Get-Process -Id $ProcessId -ErrorAction Stop
$processPath = $processInfo.ExecutablePath
$processStartTime = $null
try {
    $processStartTime = $process.StartTime.ToUniversalTime()
} catch {
    $processStartTime = $null
}

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = [Security.Principal.WindowsPrincipal]::new($identity)
$isElevated = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

$os = Get-CimInstance -ClassName Win32_OperatingSystem
$cpuNames = @(
    Get-CimInstance -ClassName Win32_Processor | ForEach-Object { $_.Name } | Sort-Object -Unique
)
$totalRamMiB = [math]::Round((([double]$os.TotalVisibleMemorySize * 1KB) / 1MB), 1)
$buildProfile = if ($processPath -match '[\\/](release)[\\/]') { "release" } else { "unknown (verify executable path)" }

if (-not (Test-Path -LiteralPath $OutputDirectory)) {
    New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
}

Write-Host "PID: $ProcessId"
Write-Host "Executable: $processPath"
Write-Host "Build profile: $buildProfile"
Write-Host "Elevated PowerShell: $isElevated"

# Detect the first main-window handle while the mandatory settling interval runs.
# If the handle already exists when this script is started, process age is an
# upper bound, not an exact visible-window timestamp.
$windowDetectedAtUtc = $null
$windowDetectionMode = "UNVERIFIED (no main window handle observed)"
$settleClock = [System.Diagnostics.Stopwatch]::StartNew()
Write-Host "Waiting $SettleSeconds seconds for startup and memory to settle..."
while ($settleClock.Elapsed.TotalSeconds -lt $SettleSeconds) {
    $process.Refresh()
    if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
        if ($null -eq $windowDetectedAtUtc) {
            $windowDetectedAtUtc = [DateTime]::UtcNow
            if ($null -ne $processStartTime) {
                $windowDetectionMode = "Observed by profiler; process-age upper bound (the window may have appeared earlier)"
                $elapsedMs = [math]::Round(($windowDetectedAtUtc - $processStartTime).TotalMilliseconds, 1)
                Write-Host "Main window handle observed; process age upper bound: $elapsedMs ms"
            } else {
                $windowDetectionMode = "Observed, but process start time unavailable"
            }
        }
    }
    $remaining = $SettleSeconds - $settleClock.Elapsed.TotalSeconds
    if ($remaining -gt 0.0) {
        Start-Sleep -Milliseconds ([math]::Min(200, [math]::Max(1, [int]($remaining * 1000))))
    }
}
$settleClock.Stop()

if (-not (Test-Path -LiteralPath $OutputDirectory)) {
    New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
}

# Prime the formatted performance-counter provider before collecting the window.
$prime = Get-ProcessCounterSnapshot -TargetPid $ProcessId
if ($null -eq $prime) {
    throw "PID $ProcessId exited or its Process performance-counter instance is unavailable after settling."
}

$sampleCount = [int][math]::Ceiling($SampleSeconds / [double]$SampleIntervalSeconds) + 1
$sampleRows = [System.Collections.Generic.List[object]]::new()
$measurementStart = [DateTime]::UtcNow
$clock = [System.Diagnostics.Stopwatch]::StartNew()

Write-Host "Collecting $sampleCount samples at $SampleIntervalSeconds-second intervals for at least $SampleSeconds seconds..."

for ($index = 0; $index -lt $sampleCount; $index++) {
    $scheduledSeconds = $index * $SampleIntervalSeconds
    $remainingMilliseconds = [int][math]::Floor(($scheduledSeconds - $clock.Elapsed.TotalSeconds) * 1000.0)
    if ($remainingMilliseconds -gt 0) {
        Start-Sleep -Milliseconds $remainingMilliseconds
    }

    $counter = Get-ProcessCounterSnapshot -TargetPid $ProcessId
    if ($null -eq $counter) {
        throw "PID $ProcessId disappeared during sample $($index + 1) of $sampleCount. Partial data was not treated as a complete run."
    }

    $privateWorkingSetBytes = [double]$counter.WorkingSetPrivate
    $workingSetBytes = [double]$counter.WorkingSet
    $privateBytes = [double]$counter.PrivateBytes
    $cpuRawPercent = [double]$counter.PercentProcessorTime
    $cpuNormalizedPercent = $cpuRawPercent / $logicalProcessors

    $sampleRows.Add([pscustomobject]@{
        TimestampUtc = [DateTime]::UtcNow.ToString("o")
        ProcessId = $ProcessId
        InstanceName = [string]$counter.Name
        PrivateWorkingSetMiB = [math]::Round(($privateWorkingSetBytes / 1MB), 3)
        TotalWorkingSetMiB = [math]::Round(($workingSetBytes / 1MB), 3)
        PrivateBytesMiB = [math]::Round(($privateBytes / 1MB), 3)
        CpuPercentNormalized = [math]::Round($cpuNormalizedPercent, 4)
        CpuPercentRaw = [math]::Round($cpuRawPercent, 4)
        LogicalProcessors = $logicalProcessors
    }) | Out-Null
}

$clock.Stop()
$measurementEnd = [DateTime]::UtcNow

$privateWorkingSetStats = Get-MetricSummary -Values ([double[]]@($sampleRows | ForEach-Object { $_.PrivateWorkingSetMiB }))
$totalWorkingSetStats = Get-MetricSummary -Values ([double[]]@($sampleRows | ForEach-Object { $_.TotalWorkingSetMiB }))
$privateBytesStats = Get-MetricSummary -Values ([double[]]@($sampleRows | ForEach-Object { $_.PrivateBytesMiB }))
$cpuStats = Get-MetricSummary -Values ([double[]]@($sampleRows | ForEach-Object { $_.CpuPercentNormalized }))

# Snapshot all descendants after the settled sample window. Their memory is kept
# separate from the main SAKUTEI PID and is never added into the main-process totals.
$processTable = @(Get-CimInstance -ClassName Win32_Process)
$processById = @{}
foreach ($entry in $processTable) {
    $processById[[int]$entry.ProcessId] = $entry
}

$descendantIds = [System.Collections.Generic.HashSet[int]]::new()
$frontier = [System.Collections.Generic.HashSet[int]]::new()
[void]$frontier.Add($ProcessId)

while ($frontier.Count -gt 0) {
    $nextFrontier = [System.Collections.Generic.HashSet[int]]::new()
    foreach ($entry in $processTable) {
        $childId = [int]$entry.ProcessId
        $parentId = [int]$entry.ParentProcessId
        if ($childId -ne $ProcessId -and $frontier.Contains($parentId) -and $descendantIds.Add($childId)) {
            [void]$nextFrontier.Add($childId)
        }
    }
    $frontier = $nextFrontier
}

$children = @(
    foreach ($childId in $descendantIds) {
        $childInfo = $processById[$childId]
        $childCounter = Get-ProcessCounterSnapshot -TargetPid $childId

        [pscustomobject]@{
            ProcessId = $childId
            ParentProcessId = [int]$childInfo.ParentProcessId
            Name = [string]$childInfo.Name
            ExecutablePath = [string]$childInfo.ExecutablePath
            PrivateWorkingSetMiB = if ($null -ne $childCounter) { [math]::Round(([double]$childCounter.WorkingSetPrivate / 1MB), 3) } else { $null }
            TotalWorkingSetMiB = if ($null -ne $childCounter) { [math]::Round(([double]$childCounter.WorkingSet / 1MB), 3) } else { $null }
            PrivateBytesMiB = if ($null -ne $childCounter) { [math]::Round(([double]$childCounter.PrivateBytes / 1MB), 3) } else { $null }
            CounterStatus = if ($null -ne $childCounter) { "sampled" } else { "UNVERIFIED (process exited or counter unavailable)" }
        }
    }
)

$csvPath = Join-Path $OutputDirectory "sakutei-$RunLabel-samples.csv"
$jsonPath = Join-Path $OutputDirectory "sakutei-$RunLabel-summary.json"
$sampleRows | Export-Csv -LiteralPath $csvPath -NoTypeInformation -Encoding UTF8

$summary = [pscustomobject]@{
    Application = "SAKUTEI"
    ProcessId = $ProcessId
    ProcessInstanceName = [string]$prime.Name
    ExecutablePath = $processPath
    BuildProfile = $buildProfile
    ProcessStartTimeUtc = if ($null -ne $processStartTime) { $processStartTime.ToString("o") } else { "UNAVAILABLE" }
    MainWindowHandleObservedAtUtc = if ($null -ne $windowDetectedAtUtc) { $windowDetectedAtUtc.ToString("o") } else { $null }
    StartupWindowMeasurement = $windowDetectionMode
    ElevatedMeasurementSession = $isElevated
    OperatingSystem = $os.Caption
    OsVersion = $os.Version
    OsBuild = $os.BuildNumber
    CpuNames = $cpuNames
    LogicalProcessors = $logicalProcessors
    PhysicalMemoryMiB = $totalRamMiB
    SettlingSeconds = $SettleSeconds
    RequestedSampleSeconds = $SampleSeconds
    ActualSampleLoopSeconds = [math]::Round($clock.Elapsed.TotalSeconds, 3)
    SampleIntervalSeconds = $SampleIntervalSeconds
    SampleCount = $sampleRows.Count
    MeasurementStartUtc = $measurementStart.ToString("o")
    MeasurementEndUtc = $measurementEnd.ToString("o")
    PercentileMethod = "Linear interpolation over sorted samples"
    Metrics = [pscustomobject]@{
        PrivateWorkingSetMiB = $privateWorkingSetStats
        TotalWorkingSetMiB = $totalWorkingSetStats
        PrivateBytesMiB = $privateBytesStats
        CpuPercentNormalized = $cpuStats
    }
    Children = $children
    GpuMemory = "UNVERIFIED (not exposed by the Process performance counter class used here)"
    SamplesCsv = $csvPath
}

$summary | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $jsonPath -Encoding UTF8

Write-Host ""
Write-Host "Results (MiB; 1 MiB = 1,048,576 bytes):"
Write-Host ("Private Working Set  P50 {0:N2} | P95 {1:N2} | MAX {2:N2}" -f $privateWorkingSetStats.P50, $privateWorkingSetStats.P95, $privateWorkingSetStats.Maximum)
Write-Host ("Total Working Set    P50 {0:N2} | P95 {1:N2} | MAX {2:N2}" -f $totalWorkingSetStats.P50, $totalWorkingSetStats.P95, $totalWorkingSetStats.Maximum)
Write-Host ("Private Bytes        P50 {0:N2} | P95 {1:N2} | MAX {2:N2}" -f $privateBytesStats.P50, $privateBytesStats.P95, $privateBytesStats.Maximum)
Write-Host ("Idle CPU normalized  AVG {0:N3}% | P95 {1:N3}% | MAX {2:N3}%" -f $cpuStats.Average, $cpuStats.P95, $cpuStats.Maximum)
Write-Host "Descendant processes: $($children.Count) (reported separately)"
Write-Host "CSV:  $csvPath"
Write-Host "JSON: $jsonPath"

if ($isElevated) {
    Write-Warning "This measurement session is elevated. Repeat as a normal, non-elevated user for the official acceptance run."
}
