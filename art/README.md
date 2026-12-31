# Pictures for the stories

Prompts for a text-to-image model: places, ready-made heroes, eight extra heroes, people, monsters and
items, all in one hand-drawn ink and watercolour style. They are plain English and work with any model.

## How to use them

1. Open the Markdown file of a story, or a single `.txt` file, and paste one prompt. Every prompt is
   complete on its own.
2. Choose the shape given with it: 3:2 for places, 3:4 for people, 4:3 for most animals, 1:1 for items and
   tokens. The pixel sizes are suggestions.
3. If your model has a field for a negative prompt, fill it in too. If not, leave it out; the prompt already
   ends with what to avoid.
4. Save the picture under the file name given, such as `silent-mill/skrit.png`.

`prompts.json` and `prompts.csv` hold the same prompts for scripts and spreadsheets.

## A good order

1. Make one place and one hero first, for example the ford and Brannoc, until you like the style. Give that
   picture to the model as a style reference for all the others, if it can take one.
2. Then the heroes and people. Make the illustration first and **give the finished illustration as a
   reference image when you make the token**, so that both show the same person.
3. Then monsters, places and items. Creatures that come in groups have two or three different tokens.

If a picture comes out with writing in it or with odd hands, run the same prompt again before changing it.

## Good to know

- Pictures marked **Show it later** give something away. Keep them back until the players have found out.
- Tokens have a plain background in one colour, so that a program can cut them into a circle and add a ring.
- The rats in the pantry of *Strašidlo na Sovinci* are the giant rats of *The Honey Fair*.
- Names are in the titles and not in the prompts, because models like to write names into the picture.

## Where the finished files go

In the repository, put them into `art/pictures/`, with the folders and file names from the prompts. The
program does not show them yet.

To change a prompt, edit `art/subjects.toml` in the repository and run `tools/art_prompts.py bundle.zip`.
It rebuilds `art/prompts.json`, checks everything and writes this bundle.
