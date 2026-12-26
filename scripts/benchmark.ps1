<#
.SYNOPSIS
  Measures the processor and memory use of Lodab, with its window open and in the tray.
.DESCRIPTION
  Counts processor cycles, which is far more precise than the usual CPU time. It runs with
  settings of its own. Exit Lodab first. Takes about 45 seconds.
.EXAMPLE
  .\scripts\benchmark.ps1
#>
#Requires -Version 7
param([string]$Exe = "$PSScriptRoot\..\target\release\lodab.exe", [int]$Seconds = 10)
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class Native {
    [DllImport("kernel32.dll")] static extern bool QueryProcessCycleTime(IntPtr process, out ulong cycles);
    public static ulong Cycles(IntPtr process) { ulong c; QueryProcessCycleTime(process, out c); return c; }
}
'@

if (Get-Process lodab -ErrorAction SilentlyContinue) { throw 'Exit Lodab first.' }
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$hz = 1e6 * (Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0').'~MHz'

function Measure-State([string]$State, [hashtable]$Options = @{}) {
    $app = Start-Process $Exe @Options -PassThru
    try {
        Start-Sleep 12 # by then, it has looked for a new version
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
    finally { Stop-Process $app }
}

$appData = $env:APPDATA
$env:APPDATA = Join-Path $env:TEMP "lodab-benchmark-$PID"
try {
    $rows = @(Measure-State 'Window open') + (Measure-State 'In the tray' @{ ArgumentList = '--tray' })
}
finally {
    Remove-Item $env:APPDATA -Recurse -ErrorAction SilentlyContinue
    $env:APPDATA = $appData
}
"$($cpu.Name.Trim()), $([Environment]::ProcessorCount) threads, $((Get-CimInstance Win32_OperatingSystem).Caption)"
$rows | Format-Table -AutoSize
