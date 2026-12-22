# Gallery wall

The one design file for PhotoCraft, LightCraft, FilmCraft, PdfCraft, VectorCraft, EffectCraft and
DesignCraft. Read it before adding or changing a screen. The compiled version is the
[`gallery-wall`](gallery-wall/) crate: colours, type, spacing, timings and the shared pieces come
from there, so an app never needs a number or a colour of its own.

**Genre: quiet.** You open these apps to make something. The work hangs on a plain wall, the tools
stay out of its way, and one red dot says where you are.

**Signature moment: Step back.** Hold Tab. Every tool leaves, the piece hangs alone with a museum
label beside it, and it all comes back when you let go. It works the same in all seven apps.

![The seven apps on the wall](docs/gallery-wall-all-apps.jpg)

## The rules

1. **The work is the only thing with colour.** Greys everywhere else, and one icon colour. The single
   accent is the red dot (`mark`): the tool in your hand, the layer you are on, the playhead, and what
   went wrong. It is never decoration, never a button, and never on a switch: a switch that is on is
   filled, a tab that is open is ink. Colours that mean something in the work (clip and layer labels,
   levels) stay.
2. **No boxes.** Hairlines and space separate things. Corners are square. Only paper laid over the
   wall (menus, dialogs, notes) and the work itself cast a shadow.
3. **One family.** Instrument Sans: big values, small labels. Numbers that change use its even-width
   figures (`fonts::Weight::Figures`), so they never jiggle. Monospace only for code.
4. **One spacing scale.** 4, 8, 12, 16, 24, 40, 64.
5. **Things settle.** A piece finds its place in 240 ms and never bounces. Tools fade in 120 ms and
   never slide.
6. **One job per screen.** If a screen has two titles, it is two screens. One filled button at most,
   for that job; links out (Discord, GitHub) are small print.
7. **Navigation never moves.** Same place, same order, in every mode of every app.

## Two walls

| | Bright wall | Dim wall | Used for |
| --- | --- | --- | --- |
| `ground` | `#EBECEC` | `#202123` | Behind the tools |
| `hang` | `#E1E3E3` | `#18191A` | Behind the work |
| `paper` | `#FAFAFA` | `#2A2B2E` | Fields, menus, dialogs, notes |
| `ink` | `#17181A` | `#ECECEA` | Text, icons, the main button |
| `label` | `#5A5D62` | `#A8AAAD` | Labels, secondary text |
| `hairline` | `#CFD1D2` | `#393B3E` | Between things |
| `selected` | `#D6D9DA` | `#3A3C40` | The selected row, with the red dot |
| `mark` | `#CF2A1A` | `#F2604D` | The red dot |

Pages, drawings and layouts start on the bright wall: PhotoCraft, PdfCraft, VectorCraft, DesignCraft.
Photographs, film and motion start on the dim wall, because a bright surround changes how people
judge exposure: LightCraft, FilmCraft, EffectCraft. Apps with a theme setting offer both.

Text is at least 4.5:1 on every surface it can land on, and tests in the crate hold that.

## Always say what happened

A person should always know three things: what just happened, how to take it back, and what to do next.
There is one pattern for this, the **note**: a slip of paper at the bottom centre of the window. All
messages go there and nowhere else. The status bar holds hints, facts and running jobs.

| Situation | What the note says | What it offers | How long |
| --- | --- | --- | --- |
| Finished, and easy to miss or hard to get back | What changed | Undo | 6 s |
| Still running | What, and how far along | Cancel, if it can be | Until it is done |
| Went wrong | What went wrong, in a sentence | The way on | 20 s, or until closed |

- A brush stroke needs no note. The work is the feedback. Deleting, flattening, merging, cropping and
  clearing do (`note::needs_a_word`).
- Never offer Undo for something that did not happen. "Nothing to remove. Select something first."
- **Nothing is never the answer.** A command that did nothing says why: "Nothing to paste. The
  clipboard has no image."
- After Undo, say what was undone, and offer Redo.
- Resting the pointer on a note keeps it there.

## The moments people skip

**Empty.** Say what goes here and how to put it there, with the button to do it. "Bare wall. Drop
something here and we'll hang it." Never a blank panel, never just "No items". Use `empty::show`, and
`start::show` for an app's first screen: the same one in every app, with recent files once there are
some.

**Error.** Treat the worst moment with the most care. Say what happened in words a person would use,
say that their work is safe if it is, and put the fix next to it. Never show a code on its own.

**Recovery.** After a crash, open with the good news: the work that came back, and when it was saved.

**Waiting.** Anything over a second shows what it is doing. Anything over ten says how far along it is.

## How it talks

Like a person who works at the gallery: calm, specific, short.

| Say | Not |
| --- | --- |
| Deleted 3 layers. **Undo** | Operation completed successfully |
| Couldn't save fox.psd. The disk is full. **Save somewhere else** | Error: ENOSPC |
| Nothing to paste. The clipboard has no image. | *(nothing at all)* |

Use counts, names and dates. No exclamation marks, no emoji, no "please", no blame.

The shared sentences live in `gallery-wall/src/words.rs`, in 15 languages. Arabic and Telugu are still
to be written there and fall back to English.

## Break it on purpose

Before calling a screen done, open it with: no document, an empty list, a file that is missing, a file
that is damaged, a full disk, no graphics card, no network, the smallest window, and the longest
language. Each of those is a screen someone will meet on a bad day.

## Adding a colour, a size or a pattern

You probably don't need one. If you do, it goes in `gallery-wall/` with a line here saying what it is
for, and all seven apps get it.
