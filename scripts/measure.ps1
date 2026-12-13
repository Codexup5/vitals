<#
.SYNOPSIS
    Measures the start time and the idle cost of the release panel against its budgets.
.DESCRIPTION
    The method of docs/perf-baseline.md. Start: Start-Process of the release exe, UI Automation polled every 25 ms for
    a top-level window of the process; the first run is cold, the rest give the median. Idle: one more start, a settle
    wait, then the process tree (CIM Win32_Process parents) and its private working set
    (Win32_PerfFormattedData_PerfProc_Process.WorkingSetPrivate). The idle panel is started suspended inside a Job
    Object and its CPU over a window is the job's accounting: every process it starts counts, the short-lived ones
    (nvidia-smi of the live sensors) included, which a snapshot of the tree would miss.
    The settle ends 20 s after the collector's five-minute sample (about 301 s after start), so the window measures
    the panel at rest; with a 300 s settle the window caught that sample or missed it by a second, 16 ms or ~600 ms
    for the same build.
    Measured, not gated: it always exits 0. It refuses to run while a vitals process runs and stops only the
    processes it started. MB is 10^6 B, as the baseline counts.
.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/measure.ps1 -Runs 1 -SettleSeconds 10 -CpuSeconds 10
#>
param(
    [string]$Exe = '',
    [int]$Runs = 5,
    [int]$SettleSeconds = 320,
    [int]$CpuSeconds = 60
)

[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'

$StartBudgetMs = 400
$PrivateBudgetMb = 120
$CpuBudgetPercent = 0.1
$WindowTimeoutMs = 30000
$PollMs = 25

if (-not $Exe) {
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path (Split-Path $PSScriptRoot -Parent) 'target' }
    $Exe = Join-Path $target 'release\vitals.exe'
}
if (-not (Test-Path -LiteralPath $Exe)) {
    Write-Output "No release exe at ${Exe}: run cargo tauri build first."
    exit 0
}
# CreateProcess resolves a relative path against the process directory, not the PowerShell location
$Exe = (Resolve-Path -LiteralPath $Exe).Path
if (Get-Process -Name 'vitals' -ErrorAction SilentlyContinue) {
    Write-Output 'A vitals process is running: close the panel (and its tray icon) and run again.'
    exit 0
}

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

// The panel in a Job Object: started suspended, assigned, resumed, so every process it starts is in the job from its
// first instruction, and the job's CPU counts the processes that have exited as well.
public static class VitalsJob {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct StartupInfo {
        public int cb; public string reserved; public string desktop; public string title;
        public int x, y, xSize, ySize, xChars, yChars, fill, flags;
        public short showWindow, reserved2; public IntPtr reserved3, stdIn, stdOut, stdErr;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct ProcessInformation { public IntPtr process, thread; public int processId, threadId; }
    [StructLayout(LayoutKind.Sequential)]
    struct BasicAccounting {
        public long totalUserTime, totalKernelTime, thisPeriodUserTime, thisPeriodKernelTime;
        public int totalPageFaults, totalProcesses, activeProcesses, totalTerminatedProcesses;
    }
    const uint CreateSuspended = 0x4;
    const int JobObjectBasicAccountingInformation = 1;

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateProcess(string app, string command, IntPtr processAttributes, IntPtr threadAttributes,
        bool inherit, uint flags, IntPtr environment, string directory, ref StartupInfo startup,
        out ProcessInformation info);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateJobObject(IntPtr attributes, string name);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern int ResumeThread(IntPtr thread);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool TerminateProcess(IntPtr process, uint exitCode);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool QueryInformationJobObject(IntPtr job, int infoClass, out BasicAccounting info, int length,
        IntPtr returned);

    public static IntPtr Job;

    public static int Start(string exe, string directory) {
        Job = CreateJobObject(IntPtr.Zero, null);
        if (Job == IntPtr.Zero) throw new System.ComponentModel.Win32Exception();
        var startup = new StartupInfo();
        startup.cb = Marshal.SizeOf(startup);
        ProcessInformation info;
        if (!CreateProcess(exe, "\"" + exe + "\"", IntPtr.Zero, IntPtr.Zero, false, CreateSuspended, IntPtr.Zero,
                directory, ref startup, out info)) throw new System.ComponentModel.Win32Exception();
        // A panel left suspended would block every later run, so a failure here ends it before throwing
        if (!AssignProcessToJobObject(Job, info.process) || ResumeThread(info.thread) == -1) {
            var error = new System.ComponentModel.Win32Exception();
            TerminateProcess(info.process, 1);
            CloseHandle(info.thread);
            CloseHandle(info.process);
            throw error;
        }
        CloseHandle(info.thread);
        CloseHandle(info.process);
        return info.processId;
    }

    // User and kernel time of every process the job has held, in milliseconds
    public static double CpuMs() {
        BasicAccounting info;
        if (!QueryInformationJobObject(Job, JobObjectBasicAccountingInformation, out info,
                Marshal.SizeOf(typeof(BasicAccounting)), IntPtr.Zero)) throw new System.ComponentModel.Win32Exception();
        return (info.totalUserTime + info.totalKernelTime) / 10000.0;
    }
}
'@

function Get-Tree([int]$RootId) {
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId
    $ids = [System.Collections.Generic.List[int]]::new()
    $ids.Add($RootId)
    $i = 0
    while ($i -lt $ids.Count) {
        foreach ($p in $all) {
            if ($p.ParentProcessId -eq $ids[$i] -and -not $ids.Contains([int]$p.ProcessId)) { $ids.Add([int]$p.ProcessId) }
        }
        $i++
    }
    return ,$ids
}

function Stop-Tree([int]$RootId) {
    $ids = Get-Tree $RootId
    foreach ($id in $ids) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
    foreach ($id in $ids) { Wait-Process -Id $id -Timeout 10 -ErrorAction SilentlyContinue }
}

function Wait-Window([int]$ProcessId) {
    $condition = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($clock.ElapsedMilliseconds -lt $WindowTimeoutMs) {
        if ($root.FindFirst([System.Windows.Automation.TreeScope]::Children, $condition)) { return $true }
        Start-Sleep -Milliseconds $PollMs
    }
    return $false
}

function Verdict([double]$Value, [double]$Budget) { if ($Value -le $Budget) { 'within' } else { 'over' } }

try {
    Write-Output "Vitals measure: $Exe"
    Write-Output ''
    Write-Output "Start (process start -> main window), $Runs run(s):"
    $times = @()
    $cold = $null
    for ($run = 1; $run -le $Runs; $run++) {
        $process = $null
        try {
            $clock = [Diagnostics.Stopwatch]::StartNew()
            $process = Start-Process -FilePath $Exe -PassThru
            $shown = Wait-Window $process.Id
            $ms = $clock.ElapsedMilliseconds
        }
        finally {
            if ($process) { Stop-Tree $process.Id }
        }
        if (-not $shown) {
            Write-Output "  run ${run}: no window within $WindowTimeoutMs ms"
            continue
        }
        $label = ''
        if ($run -eq 1) { $cold = $ms; $label = 'cold' }
        Write-Output ("  run {0}: {1} ms {2}" -f $run, $ms, $label).TrimEnd()
        $times += $ms
        Start-Sleep -Seconds 1
    }
    if ($null -ne $cold) {
        Write-Output ("  cold {0} ms, budget {1} ms: {2}" -f $cold, $StartBudgetMs, (Verdict $cold $StartBudgetMs))
    }
    if ($times.Count -gt 0) {
        $sorted = @($times | Sort-Object)
        $median = $sorted[[int][Math]::Floor(($sorted.Count - 1) / 2)]
        Write-Output ("  median {0} ms" -f $median)
    }

    Write-Output ''
    Write-Output "Idle (after $SettleSeconds s, CPU over $CpuSeconds s):"
    $process = $null
    try {
        $process = Get-Process -Id ([VitalsJob]::Start($Exe, (Split-Path $Exe -Parent)))
        if (-not (Wait-Window $process.Id)) { Write-Output "  no window within $WindowTimeoutMs ms" }
        Start-Sleep -Seconds $SettleSeconds
        $before = [VitalsJob]::CpuMs()
        Start-Sleep -Seconds $CpuSeconds
        $after = [VitalsJob]::CpuMs()
        $ids = Get-Tree $process.Id
        $perf = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Property IDProcess, WorkingSetPrivate
        $private = 0.0
        $own = 0.0
        foreach ($row in $perf) {
            if ($ids.Contains([int]$row.IDProcess)) {
                $private += $row.WorkingSetPrivate
                if ($row.IDProcess -eq $process.Id) { $own = $row.WorkingSetPrivate }
            }
        }
        $privateMb = $private / 1e6
        $cpuMs = $after - $before
        $cpuPercent = $cpuMs / ($CpuSeconds * 1000.0 * [Environment]::ProcessorCount) * 100
        Write-Output ("  processes: {0}" -f $ids.Count)
        Write-Output ("  private working set, all: {0:N1} MB, budget {1} MB: {2}" -f $privateMb, $PrivateBudgetMb, (Verdict $privateMb $PrivateBudgetMb))
        Write-Output ("  private working set, vitals.exe: {0:N1} MB" -f ($own / 1e6))
        Write-Output ("  CPU, every process started: {0:N0} ms = {1:N3} % of {2} cores, budget {3} %: {4}" -f $cpuMs, $cpuPercent, [Environment]::ProcessorCount, $CpuBudgetPercent, (Verdict $cpuPercent $CpuBudgetPercent))
    }
    finally {
        if ($process) { Stop-Tree $process.Id }
    }
}
catch {
    Write-Output "Measure stopped: $($_.Exception.Message)"
}
exit 0
