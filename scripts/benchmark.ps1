<#
.SYNOPSIS
  Measures the processor and memory use of Lydab, with its window open and in the tray.
.DESCRIPTION
  Counts processor cycles, which is far more precise than the usual CPU time. It runs with
  settings of its own. Exit Lydab first. Takes about 30 seconds.
.EXAMPLE
  .\scripts\benchmark.ps1
#>
#Requires -Version 7
param([string]$Exe = "$PSScriptRoot\..\target\release\lydab.exe", [int]$Seconds = 10)
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class Native {
    [DllImport("kernel32.dll")] static extern bool QueryProcessCycleTime(IntPtr process, out ulong cycles);
    public static ulong Cycles(IntPtr process) { ulong c; QueryProcessCycleTime(process, out c); return c; }
}
'@

if (Get-Process lydab -ErrorAction SilentlyContinue) { throw 'Exit Lydab first.' }
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$hz = 1e6 * (Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0').'~MHz'

function Measure-State([string]$State) {
    Start-Sleep 4
    $before = [Native]::Cycles($app.Handle); $clock = [Diagnostics.Stopwatch]::StartNew()
    Start-Sleep $Seconds
    $used = ([Native]::Cycles($app.Handle) - $before) / $hz / $clock.Elapsed.TotalSeconds * 100
    $app.Refresh()
    [pscustomobject]@{
        State            = $State
        'CPU, one core'  = '{0:N2}%' -f $used
        'CPU, whole PC'  = '{0:N2}%' -f ($used / [Environment]::ProcessorCount)
        'Private memory' = '{0:N1} MB' -f ($app.PrivateMemorySize64 / 1MB)
        'Working set'    = '{0:N1} MB' -f ($app.WorkingSet64 / 1MB)
    }
}

$appData = $env:APPDATA
$env:APPDATA = Join-Path $env:TEMP "lydab-benchmark-$PID"
try {
    $app = Start-Process $Exe -PassThru
    $rows = @(Measure-State 'Window open')
    [void]$app.CloseMainWindow() # goes to the tray
    $rows += Measure-State 'In the tray'
}
finally {
    if ($app) { Stop-Process $app }
    Remove-Item $env:APPDATA -Recurse -ErrorAction SilentlyContinue
    $env:APPDATA = $appData
}
"$($cpu.Name.Trim()), $([Environment]::ProcessorCount) threads, $((Get-CimInstance Win32_OperatingSystem).Caption)"
$rows | Format-Table -AutoSize
