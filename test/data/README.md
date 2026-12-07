# Search playground

Run commands from the repository root. These files provide repeated matches, case differences, word boundaries, regex metacharacters, nested paths, an empty file, a final line without a newline, and invalid UTF-8.

Examples:

```sh
grep -n 'ERROR' grep-playground/server.log
rg -n 'ERROR' grep-playground/server.log
grep -i -w 'cat' grep-playground/words.txt
rg -i -w 'cat' grep-playground/words.txt
grep -r 'ERROR' grep-playground/nested
rg 'ERROR' grep-playground/nested
```

For equivalent comparisons, check the tools' regex dialects and binary-file behavior. The commands supported by greprs depend on its current implementation.
