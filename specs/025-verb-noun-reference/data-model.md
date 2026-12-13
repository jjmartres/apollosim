# Data Model: reference

All the text is `&'static str` and every slice is `&'static`.

## Reference

| Field | Type |
| --- | --- |
| `verbs` | `&[Verb]` |
| `nouns` | `&[Noun]` |
| `programs` | `&[Program]` |

`Reference::EMPTY` has all three empty.

## Verb

`number: u8`, `name`.

## Program

`number: u8`, `name`.

## Noun

| Field | Type |
| --- | --- |
| `number` | `u8` |
| `name` | text |
| `components` | `[Component; 3]` |
| `base` | `Base` (`Octal` or `Decimal`) |
| `loadable` | `bool` |

## Component

`name`, `format: Format`.

## Format

| Value | Layout | Unit |
| --- | --- | --- |
| `Octal` | `XXXXX` | octal |
| `Hours` | `00XXX` | h |
| `Minutes` | `000XX` | min |
| `Centiseconds` | `0XX.XX` | s |
| `Vel3` | `XXXX.X` | ft/s |
| `CompAlt` | `XXXXX` | ft |
| `Pos7` | `XXXX.X` | nmi |
| `MinSec` | `XX XX` | min s |
| `TwoInt` | `XX XX` | (two integers) |
