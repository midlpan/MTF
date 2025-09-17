# MTF
Matroska Text File
###### version 0.1.1

## What's a MTF?
A Matroska Text File (MTF) is a format based on Plain Text, which allows you to divide a text document by pages, languages, metadata and bold and underlined text.

## Syntax

| Special flags | What they do         |
|---------------|----------------------|
| :::metadata   | Starts the metadata content
| :::end        | End's the metadata content
| ---anylanguage| Sets a language
| [LANGUAGE]\n NUMBER | Sets a page
| [[LINK]]      | Adds a Link (mostly to files)
| $#[bold]      | Starts bold text
| $#[underline] | Starts underlined text
| $#[rgb(R, G, B)] | Turn the text after these RGB
| $#[end]       | End's all types of special text like underlined and bold

### Example of writing metadata:
```
:::metadata
Author:	George Orwell
Cover artist :Michael Kennard
Language: English
Genre: Dystopianpolitical fictionsocial science fiction
Publisher: Secker & Warburg
Publication date: 8 June 1949
Publication place: United Kingdom
Media type: Print (hardback and paperback)
Pages: 328
OCLC: 470015866
Dewey Decimal: 823.912
LC Class: PZ3.O793 Ni2
Preceded by: Animal Farm 
:::end
```
### Example of writing pages and languages:
```
---english
1

Hello World

---portuguese
1

Olá Mundo

---spanish
1

Hola Mundo
```

### Example of writing bold and underlined text:
```
---english
1

$#[bold]Hello World$#[end]
$#[underline]Hello World$#[end]
$#[bold]$#[underline]Hello World$#[end]
```

# MTF Reader
The above program is a basic (and the first) MTF reader.

## Program syntax:
```
        A way to read MTF files

        Usage: mtf [OPTION] [FILE]...

        Arguments:
            [OPTION] [FILE] [LANGUAGE] [PAGE]

        Options:
            --read              Read a MTF file and display the content by the page and language selected.
            --seek              Read the metadata part of the MTF file.
            -h|--help           Display this message.
```
## Program Problems
- On BIG files the program could by pretty slow
- Always reading metadata the program displays a ":::" at the end
- Always reading pages the program display a "---" at the end if has a page after
- If the program don't find a language or a page will display nothing 
## Open for contribution :)
