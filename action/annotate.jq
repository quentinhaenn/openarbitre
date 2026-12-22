# Workflow commands (annotations) from `arbitre diff check --json`; run with `jq -r -f`.
def esc: gsub("%"; "%25") | gsub("\r"; "%0D") | gsub("\n"; "%0A");
def prop: esc | gsub(":"; "%3A") | gsub(","; "%2C");
def place: (capture("^(?<file>.*):(?<line>[0-9]+):(?<col>[0-9]+)$")? // {file: .})
  | "file=\(.file | prop)" + (if .line then ",line=\(.line),col=\(.col)" else "" end);
(.data // {}) as $d
| (.error // null) as $e
| (
    (($d.violations // [])[]
      | "::error \(.at | place),title=\(.invariant | prop)::\("\(.description) (\(.rule): \(.found))" | esc)"),
    (($d.unreadable // [])[]
      | "::error \(.at | place),title=\(.invariant | prop)::\(.problem | esc)"),
    (($d.weakened // [])[]
      | "::warning title=\("Invariant \(.kind)" | prop)::\("\(.invariant): \(.detail)" | esc)"),
    (if ($d.note // "" | startswith("base invariants file refused")) then
       "::warning title=diff check::\("base rules not applied: \($d.note)" | esc)"
     else empty end),
    (if $e != null and $e.id != "check_failed" then
       "::error title=diff check::\($e.message | esc)",
       (($d.problems // [])[] | "::error title=diff check::\(. | esc)")
     else empty end)
  )
