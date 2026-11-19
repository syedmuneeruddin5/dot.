param(
  [string]$Name = "spike",
  [int]$Settle = 60,
  [int]$Samples = 3,
  [int]$Interval = 20
)

$ErrorActionPreference = "Stop"

$root = Get-Process -Name $Name -ErrorAction SilentlyContinue |
  Sort-Object StartTime |
  Select-Object -Last 1
if (-not $root) { throw "no '$Name' process is running" }

Write-Host "measuring pid $($root.Id) after a $Settle s settle, $Samples samples every $Interval s"
Start-Sleep -Seconds $Settle

function Get-Tree([int]$rootId) {
  $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId
  $ids = @($rootId)
  $grew = $true
  while ($grew) {
    $grew = $false
    foreach ($p in $all) {
      if (($ids -contains $p.ParentProcessId) -and -not ($ids -contains $p.ProcessId)) {
        $ids += $p.ProcessId
        $grew = $true
      }
    }
  }
  $ids
}

for ($i = 1; $i -le $Samples; $i++) {
  $rows = foreach ($id in (Get-Tree $root.Id)) {
    $p = Get-Process -Id $id -ErrorAction SilentlyContinue
    if ($p) {
      [pscustomobject]@{
        Process = $p.ProcessName
        Id      = $id
        MB      = [math]::Round($p.WorkingSet64 / 1MB, 1)
      }
    }
  }
  $total = [math]::Round(($rows | Measure-Object MB -Sum).Sum, 1)
  Write-Host "sample $i total=$total MB"
  $rows | Sort-Object MB -Descending | Format-Table -AutoSize | Out-String | Write-Host
  if ($i -lt $Samples) { Start-Sleep -Seconds $Interval }
}
