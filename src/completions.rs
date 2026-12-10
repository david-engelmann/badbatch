//! Shell completion script generation for `badbatch`.

/// Generate a shell completion script for `bash`, `zsh`, `fish`, or `powershell`.
pub fn generate_completions(shell: &str) -> Result<String, String> {
    match shell {
        "bash" => Ok(BASH.to_string()),
        "zsh" => Ok(ZSH.to_string()),
        "fish" => Ok(FISH.to_string()),
        "powershell" | "pwsh" => Ok(POWERSHELL.to_string()),
        other => Err(format!(
            "unknown shell {other} (expected bash, zsh, fish, or powershell)"
        )),
    }
}

const BASH: &str = r#"_badbatch() {
    local cur prev
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"

    local cmds="stamp recall plan validate graph completions mcp mcp-config help"
    local flags="--fixtures --json --format --version --help"

    if [[ ${COMP_CWORD} -eq 1 ]]; then
        COMPREPLY=( $(compgen -W "${cmds} --version -V --help -h" -- "${cur}") )
        return 0
    fi

    case "${prev}" in
        --format)
            COMPREPLY=( $(compgen -W "mermaid dot json" -- "${cur}") )
            return 0
            ;;
        validate)
            COMPREPLY=( $(compgen -W "record stamp state fixtures" -- "${cur}") )
            return 0
            ;;
        completions)
            COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "${cur}") )
            return 0
            ;;
        mcp-config)
            COMPREPLY=( $(compgen -W "claude-code claude-desktop codex cursor gemini" -- "${cur}") )
            return 0
            ;;
    esac

    if [[ "${cur}" == -* ]]; then
        COMPREPLY=( $(compgen -W "${flags}" -- "${cur}") )
        return 0
    fi
}

complete -F _badbatch badbatch
"#;

const ZSH: &str = r#"#compdef badbatch

_badbatch() {
  local -a commands
  commands=(
    'stamp:Print the stamp for one recorded run record'
    'recall:Print the recall walk for one or more stamped files against a recorded current state'
    'plan:Print the execution plan for one or more stamped files against a recorded current state'
    'validate:Validate a run record, stamp, current state, or fixture directory'
    'graph:Render a recall blast-radius graph as Mermaid, Graphviz DOT, or JSON'
    'completions:Generate shell completion scripts'
    'mcp:Start the read-only local stdio MCP server'
    'mcp-config:Print client MCP configuration for Claude, Codex, Cursor, or Gemini'
    'help:Show command help'
  )

  _arguments -C \
    '(-V --version)'{-V,--version}'[Print version information]' \
    '(-h --help)'{-h,--help}'[Show help]' \
    '1:command:->cmds' \
    '*::arg:->args'

  case "$state" in
    cmds)
      _describe 'command' commands
      ;;
    args)
      case "$words[1]" in
        validate)
          _values 'kind' record stamp state fixtures
          ;;
        completions)
          _values 'shell' bash zsh fish powershell
          ;;
        mcp-config)
          _values 'client' claude-code claude-desktop codex cursor gemini
          ;;
        *)
          _arguments \
            '--fixtures[Directory of recorded judgment fixtures]:directory:_files -/' \
            '--json[Emit structured JSON output]' \
            '--format[Graph output format]:format:(mermaid dot json)'
          ;;
      esac
      ;;
  esac
}

_badbatch "$@"
"#;

const FISH: &str = r#"complete -c badbatch -f
complete -c badbatch -n "__fish_use_subcommand" -a "stamp recall plan validate graph completions mcp mcp-config help"
complete -c badbatch -n "__fish_use_subcommand" -s V -l version -d "Print version information"
complete -c badbatch -n "__fish_use_subcommand" -s h -l help -d "Show help"
complete -c badbatch -n "__fish_seen_subcommand_from validate" -a "record stamp state fixtures"
complete -c badbatch -n "__fish_seen_subcommand_from completions" -a "bash zsh fish powershell"
complete -c badbatch -n "__fish_seen_subcommand_from mcp-config" -a "claude-code claude-desktop codex cursor gemini"
complete -c badbatch -l fixtures -r -d "Directory of recorded judgment fixtures"
complete -c badbatch -l json -d "Emit structured JSON output"
complete -c badbatch -l format -xa "mermaid dot json" -d "Graph output format"
"#;

const POWERSHELL: &str = r#"Register-ArgumentCompleter -Native -CommandName badbatch -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $commands = @('stamp', 'recall', 'plan', 'validate', 'graph', 'completions', 'mcp', 'mcp-config', 'help')
    $tokens = $commandAst.CommandElements
    if ($tokens.Count -le 2) {
        $commands | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
        }
        return
    }
    $sub = $tokens[1].Value
    if ($sub -eq 'validate') {
        @('record', 'stamp', 'state', 'fixtures') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
        }
        return
    }
    if ($sub -eq 'completions') {
        @('bash', 'zsh', 'fish', 'powershell') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
        }
        return
    }
    if ($sub -eq 'mcp-config') {
        @('claude-code', 'claude-desktop', 'codex', 'cursor', 'gemini') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
        }
        return
    }
    $flags = @('--fixtures', '--json', '--format', '--version', '--help')
    $flags | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_)
    }
}
"#;
