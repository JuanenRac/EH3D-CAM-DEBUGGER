# EH3D-CAM-DEBUGGER: not yet

Good ideas that are not in the current version. Writing them here keeps anybody from implementing them early or twice.

| Idea | Why not yet | Revisit when |
|---|---|---|
| Removal of material in 3D, and a window for the heightfield of the removal | The command `removal` gives the numbers for a flat part; a part of any shape and a view in three dimensions are not here, and the path is drawn from above | the window of the suite shows a part in 3D and can be called with a program |
| Clamps taken from the job of the project | They are boxes described by hand, one to a line, and may be kept in the branch of this program; the job of the suite has no place for them | the job of the project says where its clamps are |
| The time compared with a real controller | The time is an upper bound; a real controller does not stop between moves | a program is run on a machine and the time is measured |
| The tool table of the suite, instead of tables typed by hand (`--cutter`, `--tool-length`) | The program does not read the table of another program | the tool table of the suite is read here |
| The canned cycles `G73` and `G84` to `G89`, and cycles in a program that compensates the radius | They are reported as something the reader could not understand, never as clean | the reader of the suite expands them |
| The findings of the command line and the report in other languages | Other programs read their English text and the exit code; only the window translates | a program asks for the findings as codes and values |
