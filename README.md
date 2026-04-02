# ghstat

A terminal CLI that displays today's git commit statistics in a formatted table.

## Example

```
+----------------------+
|   AMs git stat       |
|   since: midnight    |
+----------------------+
| Commits:    4        |
| Lines:      312      |
| Files:      17       |
| Avg Lines:  78.0     |
| Avg Files:  4.2      |
+----------------------+
```

## Usage

Show stats since midnight:

```sh
ghstat
```

Show stats for a custom time period:

```sh
ghstat "1 week ago"
ghstat "yesterday"
ghstat "2025-01-01"
```

Any date string accepted by `git log --since` works.

## History

This tool replaces the my old bash alias:

```bash
alias gstat='git log --since="midnight" --pretty=tformat:"%H" --numstat | awk '\''{
  if (NF == 1) {
    commits += 1
  } else if (NF == 3 && ($1 != "-" || $2 != "-")) {
    lines += ($1 != "-" ? $1 : 0) + ($2 != "-" ? $2 : 0)
    files += 1
  }
}
END {
  printf "+----------------------+\n"
  printf "|     AMs git stat     |\n"
  printf "+----------------------+\n"
  printf "| Commits:    %-8d |\n", commits
  printf "| Lines:      %-8d |\n", lines
  printf "| Files:      %-8d |\n", files
  printf "| Avg Lines:  %-7.1f  |\n", (commits ? lines/commits : 0)
  printf "| Avg Files:  %-7.1f  |\n", (commits ? files/commits : 0)
  printf "+----------------------+\n"
}'\'''
```

## License

[MIT](LICENSE)
