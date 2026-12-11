# File format notes

What AltiCraft knows about each file format it reads and writes, and how it knows it. The rules
on sources are in [../clean-room.md](../clean-room.md), section 3.

One page per format. A fact goes in before, or in the same pull request as, the code that relies
on it.

## What a fact records

| Column | What goes in it |
|---|---|
| Where | the stream, record type and offset, or the key |
| Meaning | what the value is, its unit and its range |
| Evidence | the public specification and section, or the fixture files that show it and how many agree ("619 of 619") |
| Written | whether AltiCraft writes the field or only reads it and keeps its bytes |

A fact with no evidence does not go in. When files disagree, record that too: the page says what
is known, not what is hoped.

## Sources that are not allowed

The source code of GPL, LGPL or AGPL tools and documents written from it; a product's SDK, its
install and the sample files shipped with it. If a note here turns out to come from one of
these, remove it and the code that relies on it, and say so in the pull request.
