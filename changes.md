# Heap

Inside the heap, the strings and globals HashMaps have no references (although
you could say that ObjHandle is a reference). In the C implementation, both
re-use the same objects as the rest of the code, everything lives in memory,
and those just reference it. I'd like to make something similar. As of now, I
have a few duplicate copies of the same String in different places in memory,
which seems wasteful.

For example, for the strings HashMap, the String appears twice. In the key,
and (after redirection, through the ObjHandle) in the value.

# Variables

## Const variables.

Title self-explanatory. 

## More than 256 local variables in scope at a time.

Idem.

# Jumps

- Add more specialised instructions for AND/OR/different types of jumps.

- Allow negative jumps (instead of separate loop instruction).

- add switch statement

- add break (maybe even breaking out of multiple loops?) and continue

- add ternary (maybe the rust way?)
