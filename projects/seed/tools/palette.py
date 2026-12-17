"""Rebuild the starter art from the original shared sprite library.

Developer-only: run python tools/palette.py with Pillow installed. The three
PNG files are standalone; neither Python nor the originals are runtime inputs.
For a detached checkout pass the original assets directory as the first argument.
"""
from pathlib import Path
import sys

from PIL import Image, ImageDraw


PROJECT = Path(__file__).resolve().parents[1]
SIZE = 32

# Each entry is one column. T and C refer to the original tiles and cast sheets,
# respectively. Only their first two rows (the two idle frames) are used.
SLOTS = (
    # 00–07 floor, wall, variants, spikes, water, cracked wall, crate
    'T0', 'T4', 'T1', 'T5', 'T25', 'T47', 'T26', 'crate',
    # 08–15 plate, lever, portal, up, down, witch, cat merchant, hero
    'T53', 'T24', 'T27', 'T12', 'T13', 'C1', 'C3', 'C0',
    # 16–23 doors, keys, potion, attack and defense gems, coins
    'T8', 'T9', 'T14', 'T15', 'T17', 'T19', 'T20', 'T30',
    # 24–31 bread, pick, feather, two swords, two shields, gold charm
    'T29', 'T28', 'T35', 'T21', 'T59', 'T22', 'T60', 'T38',
    # 32–39 slime, bat, skeleton, flame, guard, jellyfish, turtle, ninja
    'C4', 'C5', 'C6', 'C7', 'C8', 'C9', 'C18', 'C20',
    # 40–47 vampire, mage, knight, dragon, chest, gate, on lever, princess
    'C21', 'C24', 'C29', 'C15', 'T31', 'T49', 'T54', 'C2',
)


def crate(frame):
    """A movable wooden crate, distinct from the loot chest."""
    image = Image.new('RGBA', (SIZE, SIZE))
    d = ImageDraw.Draw(image)
    ink, dark, wood, edge, light = '#140f27', '#5b3039', '#a55337', '#e28a42', '#ffd27c'
    d.ellipse((2, 24, 29, 30), fill=(12, 8, 28, 110))
    d.rectangle((3, 3, 28, 28), fill=dark, outline=ink)
    d.rectangle((4, 4, 27, 24), fill=edge)
    d.rectangle((4, 4, 27, 4), fill=light)
    d.rectangle((4, 7, 27, 27), fill=wood)
    d.rectangle((7, 10, 24, 24), fill=dark)
    for x in (8, 12, 16, 20):
        d.rectangle((x, 11, x + 2, 23), fill=wood)
        d.line((x, 11, x, 23), fill='#c26b3b')
    for x in (4, 25):
        d.rectangle((x, 8, x + 1, 26), fill=edge)
        d.line((x, 8, x, 24), fill=light)
    for a, b in ((6, 25), (25, 6)):
        for offset, color in enumerate((light, edge, edge, dark)):
            d.line((a, 8 + offset, b, 23 + offset), fill=color)
    for y in (7, 24):
        d.rectangle((4, y, 27, y + 2), fill=edge)
        d.line((4, y, 27, y), fill=light)
        for x in (5, 25):
            d.rectangle((x - 1, y, x + 2, y + 2), fill='#4f4761')
            d.rectangle((x, y, x + 1, y + 1), fill='#9eabc4')
            d.point((x + frame, y), fill='#fffee4')
    return image


def build(source):
    dest = PROJECT / 'assets'
    dest.mkdir(exist_ok=True)
    sheets = {'T': Image.open(source / 'tiles.png').convert('RGBA'),
              'C': Image.open(source / 'cast.png').convert('RGBA')}

    def cell(key, frame):
        if key == 'crate':
            return crate(frame)
        x, y = SIZE * int(key[1:]), SIZE * frame
        return sheets[key[0]].crop((x, y, x + SIZE, y + SIZE))

    atlas = Image.new('RGBA', (SIZE * len(SLOTS), SIZE * 2))
    for column, key in enumerate(SLOTS):
        for frame in range(2):
            sprite = cell(key, frame)
            if column == 4:  # The original spikes are a transparent overlay.
                sprite = Image.alpha_composite(cell(SLOTS[0], frame), sprite)
            atlas.paste(sprite, (SIZE * column, SIZE * frame))
    atlas.save(dest / 'atlas.png')

    actor = cell(SLOTS[13], 0)
    actor = actor.crop(actor.getbbox())
    actor = actor.resize((actor.width * 4, actor.height * 4), Image.Resampling.NEAREST)
    portrait = Image.new('RGBA', (120, 144))
    portrait.paste(actor, ((120 - actor.width) // 2, (144 - actor.height) // 2))
    portrait.save(dest / 'portrait.png')

    cover = Image.open(source / 'twilight.png').convert('RGBA')
    cover.resize((640, 400), Image.Resampling.NEAREST).save(dest / 'cover.png')


if __name__ == '__main__':
    build(Path(sys.argv[1]) if len(sys.argv) > 1 else PROJECT.parents[1] / 'assets')
