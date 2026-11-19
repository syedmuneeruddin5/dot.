# The logical day is the storage key and the file name

Work after midnight belongs to the previous day, so a day file is named by its logical day — the `YYYY-MM-DD` of local now minus the day start hour — not by the wall-clock date. Every read, write, rollover and prune goes through that one conversion.

Considered options: naming files by the wall-clock date and tagging each item with its logical day — more state, and a late night split across two files.

Consequences: changing the day start hour later shifts file naming for future days only; existing files keep their names.
