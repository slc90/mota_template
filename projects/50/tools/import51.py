"""Import the supplied 51.zip as data. Never load or execute its game engine."""

import argparse
import hashlib
import json
from pathlib import Path
from zipfile import ZipFile

SOURCE = "8584c2a75666c5aa104b7ab91cad0c84dc994b82ce6e867dd38fcd68a3151399"
ROOT = Path(__file__).resolve().parents[1] / "assets"
PREFIX = "51/project/"


def read_object(z, name):
    # Only the right hand side of each data assignment is JSON. In particular,
    # strings in `function` and `script` fields must never be passed to a JS VM.
    text = z.read(PREFIX + name + ".js").decode("utf-8-sig")
    return json.loads(text.split("=", 1)[1].strip().removesuffix(";"))


def import_tower(archive, dest):
    with archive.open("rb") as source:
        if hashlib.sha256(source.read()).hexdigest() != SOURCE:
            raise ValueError("不是本项目适配的 51.zip（50层魔塔 Ver 3.0），未写入任何文件")
        source.seek(0)
        with ZipFile(source) as z:
            meta = read_object(z, "data")
            ids = meta["main"]["floorIds"]
            if ids != [f"MT{i}" for i in range(51)]:
                raise ValueError("楼层清单与当前版本不匹配")
            data = {
                "source": SOURCE,
                "meta": meta,
                "floors": [read_object(z, "floors/" + i) for i in ids],
                "maps": read_object(z, "maps"),
                "icons": read_object(z, "icons"),
                "enemies": read_object(z, "enemys"),
                "items": read_object(z, "items"),
                "common": read_object(z, "events")["commonEvent"],
            }
            # Do not extract paths from the archive or copy the editor/server.
            files = {}
            for member in z.namelist():
                if not member.startswith(PREFIX):
                    continue
                folder, _, name = member[len(PREFIX):].partition("/")
                if not name or Path(name).name != name:
                    continue
                if folder in ("images", "materials", "tilesets") and name.endswith((".png", ".jpg")):
                    target = folder
                elif folder == "fonts" and name == "number.ttf":
                    target = folder
                elif folder in ("bgms", "sounds") and name.endswith(".mp3"):
                    target = "audio"
                else:
                    continue
                path = dest / target / name
                if path in files:
                    raise ValueError(f"素材重名: {name}")
                files[path] = z.read(member)
    files[dest / "tower.json"] = json.dumps(
        data, ensure_ascii=False, separators=(",", ":")
    ).encode("utf-8")
    for path, content in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        if path.is_file() and path.read_bytes() == content:
            continue
        temp = path.with_suffix(path.suffix + ".tmp")
        temp.write_bytes(content)
        temp.replace(path)
    print(f"{meta['firstData']['title']} {meta['firstData']['version']}: "
          f"{len(ids)} 张地图，{len(files)-1} 个原始素材 → {dest}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, help="原始 51.zip 文件")
    parser.add_argument("--out", type=Path, default=ROOT, help="输出素材目录")
    args = parser.parse_args()
    import_tower(args.archive, args.out)
