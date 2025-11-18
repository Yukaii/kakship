declare-option -docstring "modelinefmt backup value." str kakship_modelinefmt_bak %opt{modelinefmt}

define-command -docstring "kakship-enable: require kakship module and enable kakship for all regular windows." \
kakship-enable %{
	remove-hooks global kakship(-.*)?
	hook -group kakship global WinCreate ^[^*].*[^*]$ %{
		require-module kakship
		hook -group kakship window NormalIdle "" starship-modeline
	}
}

provide-module kakship %{

define-command -hidden -docstring "set modeline using kakship" starship-modeline %{
	nop %sh{ {
		# trigger var export: kak_buffile, kak_session, kak_client, kak_config, kak_cursor_line, kak_buf_line_count
		#                     kak_opt_lsp_diagnostic_error_count, kak_opt_lsp_diagnostic_warning_count,  kak_opt_lsp_diagnostic_hint_count
		#                     kak_opt_lsp_modeline_code_actions, kak_opt_lsp_modeline_progress, kak_opt_lsp_modeline
		dir=${kak_buffile%/*}
		[ "$dir" != "$kak_buffile" ] && cd $dir
		out=$(kakship prompt)
		tmp="$(mktemp -t kakship_modeline.XXXXXX)"
		printf "%s" "$out" > "$tmp"
		{
			printf "evaluate-commands -client '%s' %%{\n" "$kak_client"
			printf "set-option window modelinefmt_right_align false\n"
			printf "set-option window modelinefmt %%sh{ cat %s }\n" "$tmp"
			printf "}\n"
		} | kak -p ${kak_session}
		rm -f "$tmp"
	} > /dev/null 2>&1 < /dev/null & }
}

define-command -docstring "disable starship modeline" kakship-disable %{
	remove-hooks global kakship(-.*)?
	remove-hooks window kakship(-.*)?
	set-option window modelinefmt %opt{kakship_modelinefmt_bak}
}

}
