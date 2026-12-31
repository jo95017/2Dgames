# FDR-016: The Stamp Mystery

**Status:** Active
**Last reviewed:** 2026-12-31

## Overview

Eight letters have lost their countries. The player works out each from clue stamps, and collects the stamps of the countries in an album. Keyboard or mouse, no typing.

## Behavior

- A letter is one of 193 countries. Its clues turn up one at a time: a food or an animal, a landmark, the neighbours, the capital, the flag, and last the shape on the map. The player may answer after any of them, and fewer clues earn more.
- The countries to choose from are 4 at skill 1 and 16 at skill 5. At higher skills more of them are neighbours or have flags that look alike.
- A wrong answer costs one of three ink pads and shows the next clue.
- In letters 3 and 6 the country is named and the player finds it on the map, first in the world and then on a nearer chart. The clues there are the continent, the shape and the neighbours.
- A solved letter shows the country's stamp, flag, place, capital and one fact.
- The album is kept between games, with a place for every country. A damaged file loses stamps and does not stop the game.

## Design Decisions

### 1. The countries are UN members and Vatican City, without Israel and Palestine

**Decision:** 193 countries. Israel, Palestine, Taiwan, Kosovo, Western Sahara and other disputed places are left out, and are grey land without a name. The United Kingdom is one country, and its four parts are in its fact.

**Why:** The game must give one right answer. The player who asked for it decided which disputes to keep out.

**Tradeoff:** A child who looks for a country that is left out will not find it. Disputed borders between countries that are in still have to be drawn somewhere: they follow Natural Earth's edition for the United Kingdom, simplified.

### 2. A clue is left out where it fits another country on the page

**Decision:** Each clue lists the other countries it is true of. A clue that fits another choice is not shown.

**Why:** Coffee, volcanoes and red-and-white flags belong to many countries, and a true answer must never be marked wrong.

**Tradeoff:** At skills 3 to 5 a letter can have one or two clues fewer.

### 3. Every fact names its article and revision

**Decision:** As in Creature Detective, Wikipedia is the source, and the tables record the article and the revision read. Each country goes by its article's title, except Ireland, which goes by its own name.

**Why:** An answer that is doubted can be looked up as it was read.

### 4. Maps and flags are cut into shapes beforehand

**Decision:** Scripts turn public domain maps and flags into outlines and triangles, which the game fills like its other drawings.

**Why:** The games have no picture files, and a frame must stay under 40,000 corners for a Raspberry Pi.

**Tradeoff:** Coasts and coats of arms are simplified. If the list of countries changes, both files must be made again.

## Related

- **ADRs:** ADR-003 (1920x1080), ADR-004 (a program and releases of its own)
- **FDRs:** FDR-014 (Creature Detective), whose rules for facts it follows and whose animals it borrows
