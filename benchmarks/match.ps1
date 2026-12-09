param(
    [Parameter(Mandatory)][string]$Fastchess,
    [string]$Opponent = 'target/release/chess_engine.exe',
    [string]$Clock = '1+0.02',
    [int]$Concurrency = 4
)
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot/.."
try {
    cargo build --release --locked --example openings --bin chess_engine
    if ($LASTEXITCODE) { throw 'Release build failed' }
    $run = New-Item -ItemType Directory -Path ("target/match-" + [guid]::NewGuid())
    $book = Join-Path $run.FullName 'openings.epd'
    $pgn = Join-Path $run.FullName 'games.pgn'
    target/release/examples/openings.exe | Set-Content -Encoding ascii $book
    if ((Get-Content $book | Sort-Object -Unique).Count -ne 100) { throw 'Incomplete opening suite' }
    $candidate = (Resolve-Path 'target/release/chess_engine.exe').Path
    $other = (Resolve-Path $Opponent).Path
    Copy-Item $candidate (Join-Path $run.FullName 'candidate.exe')
    $runner = (Get-Command $Fastchess).Source
    [ordered]@{
        candidate = (Get-FileHash $candidate).Hash; opponent = (Get-FileHash $other).Hash
        runner = (Get-FileHash $runner).Hash; openings = (Get-FileHash $book).Hash
        cpu = $env:PROCESSOR_IDENTIFIER; rust = (rustc -V); clock = $Clock; concurrency = $Concurrency
    } | ConvertTo-Json | Set-Content (Join-Path $run.FullName 'manifest.json')
    & $runner -engine "cmd=$candidate" name=Candidate -engine "cmd=$other" name=Reference -each "tc=$Clock" -openings "file=$book" format=epd order=sequential -rounds 100 -games 2 -repeat -concurrency $Concurrency -pgnout "file=$pgn" | Tee-Object -FilePath (Join-Path $run.FullName 'match.log')
    if ($LASTEXITCODE) { throw 'Tournament runner failed' }
    Write-Output "Match artifacts: $($run.FullName)"
} finally { Pop-Location }