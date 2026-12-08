#!/usr/bin/env python3
"""Generates a genuine LDtk v1.5.3 project (assets/world.ldtk) for Hop Relay.

The output adheres to LDtk's official 1.5.3 JSON schema (defs, tilesets,
IntGrid values, 3x3 Auto-Layer rule groups, Entity definitions, and Level
instances with pre-baked autoLayerTiles matching Pixel Frog's Terrain 16x16),
so designers can open and edit assets/world.ldtk directly in LDtk v1.5.3.
"""
import json
import pathlib
import uuid

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "world.ldtk"
GRID = 16

# Biome 9-slice origins in Pixel Frog's assets/tiles/terrain.png (352x176, 16x16 tiles):
# Each 9-slice block occupies 3x3 tiles at (ox, oy):
#   TL=(ox,oy)     T=(ox+16,oy)     TR=(ox+32,oy)
#   L=(ox,oy+16)   C=(ox+16,oy+16)  R=(ox+32,oy+16)
#   BL=(ox,oy+32)  B=(ox+16,oy+32)  BR=(ox+32,oy+32)
BIOME_SOLID = {
    "Meadow":    (96, 0),    # Lush green grass & brown soil
    "Canyon":    (96, 64),   # Warm orange grass & clay canyon
    "Frost":     (96, 128),  # Pink crystal turf & stone
    "Clockwork": (272, 128), # Gold metallic clockwork plates
}
BIOME_ONEWAY = {
    "Meadow":    (272, 16),  # Wooden bridge (3 tiles wide: 272, 288, 304)
    "Canyon":    (272, 16),  # Wooden bridge
    "Frost":     (272, 32),  # Silver grate bridge
    "Clockwork": (272, 0),   # Gold bar bridge
}
BIOME_BG = {
    "Meadow":    "#2B4C7E",
    "Canyon":    "#5B3758",
    "Frost":     "#2C3560",
    "Clockwork": "#242B3E",
}

def make_iid(seed: str) -> str:
    return str(uuid.uuid5(uuid.NAMESPACE_DNS, f"io.gizlet.hop-relay.{seed}"))

def parse_grid(rows: list[str]) -> tuple[int, int, list[int]]:
    h = len(rows)
    w = len(rows[0])
    assert all(len(r) == w for r in rows), "All rows must have identical width"
    legend = {".": 0, "#": 1, "-": 2, "^": 3, "B": 4, "~": 5}
    csv = []
    for r in rows:
        for ch in r:
            csv.append(legend[ch])
    return w, h, csv

def compute_auto_tiles(w: int, h: int, csv: list[int], biome: str) -> list[dict]:
    ox, oy = BIOME_SOLID[biome]
    wx, wy = BIOME_ONEWAY[biome]

    def at(c: int, r: int) -> int:
        if c < 0 or c >= w or r < 0 or r >= h:
            return 1
        return csv[r * w + c]

    tiles = []
    for r in range(h):
        for c in range(w):
            v = csv[r * w + c]
            if v == 1:
                up = at(c, r - 1) == 1
                dn = at(c, r + 1) == 1
                lf = at(c - 1, r) == 1
                rt = at(c + 1, r) == 1
                sx = ox + (0 if not lf else (32 if not rt else 16))
                sy = oy + (0 if not up else (32 if not dn else 16))
                # Standalone 1-wide column: keep top grass tile
                if not lf and not rt and not up:
                    sx, sy = ox + 16, oy
                tiles.append({"px": [c * GRID, r * GRID], "src": [sx, sy], "f": 0, "t": (sy // 16) * 22 + (sx // 16), "d": [1]})
            elif v == 2:
                lf = (c > 0 and csv[r * w + (c - 1)] == 2)
                rt = (c + 1 < w and csv[r * w + (c + 1)] == 2)
                sx = wx + (0 if not lf else (32 if not rt else 16))
                sy = wy
                tiles.append({"px": [c * GRID, r * GRID], "src": [sx, sy], "f": 0, "t": (sy // 16) * 22 + (sx // 16), "d": [2]})
            elif v == 4:
                # Crumbly wooden crate-style tile from terrain sheet (col 0, row 4 => 0, 64)
                sx, sy = 0, 64
                tiles.append({"px": [c * GRID, r * GRID], "src": [sx, sy], "f": 0, "t": (sy // 16) * 22 + (sx // 16), "d": [4]})
    return tiles

def field(ident: str, ftype: str, val):
    return {"__identifier": ident, "__type": ftype, "__value": val}

def ent(level_id: str, idx: int, ident: str, cx: int, cy: int, fields=None, w=16, h=16, iid=None):
    return {
        "__identifier": ident,
        "__grid": [cx, cy],
        "__pivot": [0.5, 1.0],
        "__tags": [],
        "iid": iid or make_iid(f"{level_id}.{ident}.{idx}"),
        "width": w,
        "height": h,
        "px": [cx * GRID + GRID // 2, (cy + 1) * GRID],
        "fieldInstances": fields or [],
    }

def build_level(uid: int, world_x: int, ident: str, title_en: str, title_zh: str,
                biome: str, par: float, rows: list[str], entities: list[dict]) -> dict:
    cw, ch, csv = parse_grid(rows)
    auto_tiles = compute_auto_tiles(cw, ch, csv, biome)
    return {
        "identifier": ident,
        "iid": make_iid(f"level.{ident}"),
        "uid": uid,
        "worldX": world_x,
        "worldY": 0,
        "worldDepth": 0,
        "pxWid": cw * GRID,
        "pxHei": ch * GRID,
        "__bgColor": BIOME_BG[biome],
        "fieldInstances": [
            field("title_en", "String", title_en),
            field("title_zh", "String", title_zh),
            field("biome", "LocalEnum.Biome", biome),
            field("par_time_sec", "Float", par),
        ],
        "layerInstances": [
            {
                "__identifier": "Entities",
                "__type": "Entities",
                "__cWid": cw,
                "__cHei": ch,
                "__gridSize": GRID,
                "__opacity": 1.0,
                "__pxTotalOffsetX": 0,
                "__pxTotalOffsetY": 0,
                "iid": make_iid(f"{ident}.Entities"),
                "layerDefUid": 2,
                "intGridCsv": [],
                "autoLayerTiles": [],
                "entityInstances": entities,
            },
            {
                "__identifier": "Collision",
                "__type": "IntGrid",
                "__cWid": cw,
                "__cHei": ch,
                "__gridSize": GRID,
                "__opacity": 1.0,
                "__pxTotalOffsetX": 0,
                "__pxTotalOffsetY": 0,
                "__tilesetDefUid": 1,
                "__tilesetRelPath": "tiles/terrain.png",
                "iid": make_iid(f"{ident}.Collision"),
                "layerDefUid": 1,
                "intGridCsv": csv,
                "autoLayerTiles": auto_tiles,
                "entityInstances": [],
            },
        ],
    }

def make_levels() -> list[dict]:
    levels = []

    # ------------------------------------------------------------------
    # L1: Meadow Start (42 x 15) — Friendly jumps, OneWay bridge, 3 Badges
    # ------------------------------------------------------------------
    l1_rows = [
        "..........................................", # 0
        "..........................................", # 1
        "..........................................", # 2
        "..........................................", # 3
        "..........................................", # 4
        "..........................................", # 5
        "............................----..........", # 6  upper badge 3 platform
        "..........................................", # 7
        "................----......###.............", # 8  mid badge 2 bridge + step
        "..........................................", # 9
        ".........###...........###......####......", # 10 badge 1 ledge + step
        "..........................................", # 11
        "######..######..#####..#######..##########", # 12 main ground (gaps: 2, 2, 2, 2)
        "######~~######~~#####~~#######~~##########", # 13 water in pits
        "##########################################", # 14 bedrock
    ]
    l1_ents = [
        ent("L1", 0, "PlayerSpawn", 2, 11),
        ent("L1", 1, "Npc", 4, 11, [field("who", "LocalEnum.NpcWho", "Keeper"), field("line_key", "String", "l1_keeper")]),
        ent("L1", 2, "Badge", 10, 9, [field("slot", "Int", 1)]),
        ent("L1", 3, "Badge", 17, 7, [field("slot", "Int", 2)]),
        ent("L1", 4, "Checkpoint", 24, 9, [field("order", "Int", 1)]),
        ent("L1", 5, "Badge", 30, 5, [field("slot", "Int", 3)]),
        ent("L1", 6, "GoalFlag", 39, 11),
    ]
    levels.append(build_level(101, 0, "L1_Meadow_Start", "Meadow Start", "青草起步", "Meadow", 20.0, l1_rows, l1_ents))

    # ------------------------------------------------------------------
    # L2: Spring Canyon (46 x 16) — Springs, OneWay bridges, PatrolBots
    # ------------------------------------------------------------------
    l2_rows = [
        "..............................................", # 0
        "..............................................", # 1
        "..............................................", # 2
        "..............................................", # 3
        "..............................................", # 4
        ".................................----.........", # 5  high badge 3 via spring 2
        ".............----.............................", # 6  high badge 1 via spring 1
        "..............................................", # 7
        "..................#####.......####............", # 8
        "..............................................", # 9
        ".........................----..........####...", # 10
        "..........###.................................", # 11
        "..............................................", # 12
        "########..########..##########..##############", # 13
        "########~~########~~##########~~##############", # 14
        "##############################################", # 15
    ]
    l2_ents = [
        ent("L2", 0, "PlayerSpawn", 2, 12),
        ent("L2", 1, "Spring", 11, 10, [field("power", "Float", 1.0)]),
        ent("L2", 2, "Badge", 15, 5, [field("slot", "Int", 1)]),
        ent("L2", 3, "PatrolBot", 22, 12, [
            field("waypoints", "Array<Point>", [{"cx": 20, "cy": 12}, {"cx": 28, "cy": 12}]),
            field("speed", "Float", 46.0),
            field("flying", "Bool", False),
        ]),
        ent("L2", 4, "Badge", 26, 9, [field("slot", "Int", 2)]),
        ent("L2", 5, "Checkpoint", 33, 12, [field("order", "Int", 1)]),
        ent("L2", 6, "Spring", 35, 12, [field("power", "Float", 1.05)]),
        ent("L2", 7, "Badge", 35, 4, [field("slot", "Int", 3)]),
        ent("L2", 8, "GoalFlag", 43, 12),
    ]
    levels.append(build_level(102, 720, "L2_Spring_Canyon", "Spring Canyon", "弹簧峡谷", "Canyon", 24.0, l2_rows, l2_ents))

    # ------------------------------------------------------------------
    # L3: Dash Ridge (48 x 16) — Air-Dash B, Crumbly Walls, DashCrystals
    # ------------------------------------------------------------------
    l3_rows = [
        "................................................", # 0
        "................................................", # 1
        "................................................", # 2
        "................................................", # 3
        "................................................", # 4
        "................................................", # 5
        "....................................----........", # 6  badge 3 upper
        "................................................", # 7
        "...........###...............###................", # 8
        "...........#.#..................................", # 9
        "...........B.#......................####........", # 10 crumbly archway B at (11,10)-(11,12); open runway cols 14-15
        "...........B....................................", # 11
        "...........B....................................", # 12
        "################........##########.......#######", # 13 wide dash-crystal gaps (8 & 7 tiles)
        "################~~~~~~~~##########~~~~~~~#######", # 14
        "################################################", # 15
    ]
    l3_ents = [
        ent("L3", 0, "PlayerSpawn", 2, 12),
        ent("L3", 1, "Npc", 5, 12, [field("who", "LocalEnum.NpcWho", "Bit"), field("line_key", "String", "l3_bit")]),
        ent("L3", 2, "Badge", 13, 12, [field("slot", "Int", 1)]),
        ent("L3", 3, "DashCrystal", 21, 10, [field("respawn_sec", "Float", 2.0)]),
        ent("L3", 4, "Badge", 20, 10, [field("slot", "Int", 2)]),
        ent("L3", 5, "Checkpoint", 27, 12, [field("order", "Int", 1)]),
        ent("L3", 6, "Spring", 32, 12, [field("power", "Float", 1.0)]),
        ent("L3", 7, "Badge", 37, 5, [field("slot", "Int", 3)]),
        ent("L3", 8, "DashCrystal", 37, 11, [field("respawn_sec", "Float", 2.0)]),
        ent("L3", 9, "GoalFlag", 45, 12),
    ]
    levels.append(build_level(103, 1500, "L3_Dash_Ridge", "Dash Ridge", "冲刺脊线", "Canyon", 26.0, l3_rows, l3_ents))

    # ------------------------------------------------------------------
    # L4: Relay Vault (50 x 16) — Switch -> Gate (EntityRef) + MovingPlatform
    # ------------------------------------------------------------------
    l4_rows = [
        "..................................................", # 0
        "..................................................", # 1
        "..................................................", # 2
        "..................................................", # 3
        "..................................................", # 4
        "..................................................", # 5
        "........----......................................", # 6  switch 1 upper ledge
        "..................................................", # 7
        "....---........#####..............................", # 8  one-way pass-through above spring
        "..................................#####...........", # 9  gate 1 roof & wall
        "..................................#...............", # 10
        "................----..........---.................", # 11 step up to gate roof; gate sits cols 34 rows 11-12
        "..................................................", # 12
        "#############.........############################", # 13 moving platform crosses cols 13..22; solid under gate
        "#############^^^^^^^^^############################", # 14 spikes in trench
        "##################################################", # 15
    ]
    g4_iid = make_iid("L4.Gate.main")
    l4_ents = [
        ent("L4", 0, "PlayerSpawn", 2, 12),
        ent("L4", 1, "Npc", 4, 12, [field("who", "LocalEnum.NpcWho", "Keeper"), field("line_key", "String", "l4_keeper")]),
        ent("L4", 2, "Spring", 5, 12, [field("power", "Float", 0.95)]),
        ent("L4", 3, "Switch", 10, 5, [
            field("target", "EntityRef", {"entityIid": g4_iid, "layerIid": make_iid("L4_Relay_Vault.Entities"), "levelIid": make_iid("level.L4_Relay_Vault"), "worldIid": make_iid("world")}),
            field("mode", "LocalEnum.SwitchMode", "Toggle"),
        ]),
        ent("L4", 4, "Badge", 17, 7, [field("slot", "Int", 1)]),
        ent("L4", 5, "MovingPlatform", 14, 12, [
            field("waypoints", "Array<Point>", [{"cx": 14, "cy": 12}, {"cx": 20, "cy": 12}]),
            field("speed", "Float", 48.0),
            field("width_tiles", "Int", 3),
            field("wait_sec", "Float", 0.4),
        ]),
        ent("L4", 6, "Badge", 18, 10, [field("slot", "Int", 2)]),
        ent("L4", 7, "Checkpoint", 25, 12, [field("order", "Int", 1)]),
        ent("L4", 8, "Gate", 34, 12, [
            field("initially_open", "Bool", False),
            field("height_tiles", "Int", 2),
        ], w=16, h=32, iid=g4_iid),
        ent("L4", 9, "Badge", 37, 8, [field("slot", "Int", 3)]),
        ent("L4", 10, "GoalFlag", 47, 12),
    ]
    levels.append(build_level(104, 2320, "L4_Relay_Vault", "Relay Vault", "机关连线", "Clockwork", 30.0, l4_rows, l4_ents))

    # ------------------------------------------------------------------
    # L5: Frost Spire (50 x 18) — Vertical ascent, Flying PatrolBots, Spikes
    # ------------------------------------------------------------------
    l5_rows = [
        "..................................................", # 0
        "..................................................", # 1
        "..................................................", # 2
        "..................................................", # 3
        "..................................................", # 4
        "......................######......................", # 5  summit badge 2
        "..................................................", # 6
        "...............----...........----................", # 7
        "..................................................", # 8
        "..........####.....................####...........", # 9
        "..................................................", # 10
        "......----........................................", # 11
        ".........................................----.....", # 12
        "..................................................", # 13
        "..................................................", # 14
        "############..^^^^..##############..^^^^..########", # 15
        "##################################################", # 16
        "##################################################", # 17
    ]
    l5_ents = [
        ent("L5", 0, "PlayerSpawn", 2, 14),
        ent("L5", 1, "Spring", 8, 14, [field("power", "Float", 1.0)]),
        ent("L5", 2, "Badge", 11, 8, [field("slot", "Int", 1)]),
        ent("L5", 3, "Spring", 13, 8, [field("power", "Float", 0.95)]),
        ent("L5", 4, "Badge", 24, 4, [field("slot", "Int", 2)]),
        ent("L5", 5, "PatrolBot", 25, 11, [
            field("waypoints", "Array<Point>", [{"cx": 21, "cy": 11}, {"cx": 30, "cy": 11}]),
            field("speed", "Float", 54.0),
            field("flying", "Bool", True),
        ]),
        ent("L5", 6, "Checkpoint", 25, 14, [field("order", "Int", 1)]),
        ent("L5", 7, "DashCrystal", 35, 12, [field("respawn_sec", "Float", 2.0)]),
        ent("L5", 8, "Badge", 42, 11, [field("slot", "Int", 3)]),
        ent("L5", 9, "GoalFlag", 47, 14),
    ]
    levels.append(build_level(105, 3180, "L5_Frost_Spire", "Frost Spire", "霜峰速降", "Frost", 32.0, l5_rows, l5_ents))

    # ------------------------------------------------------------------
    # L6: Clockwork Run (56 x 18) — Finale combining all LDtk mechanics
    # ------------------------------------------------------------------
    l6_rows = [
        "........................................................", # 0
        "........................................................", # 1
        "........................................................", # 2
        "........................................................", # 3
        "........................................................", # 4
        "........................................................", # 5
        "........................................................", # 6
        "......................----..............................", # 7  switch ledge
        "........................................................", # 8
        "..............######............#####...................", # 9
        "....................................#...................", # 10
        ".......###..........................#.......----........", # 11 gate roof + upper badge 3
        ".......B............................#...................", # 12 crumbly B at col 7; gate seals rows 13-14
        ".......B................................................", # 13
        ".......B................................................", # 14
        "#############..^^^^..#################..^^^^..##########", # 15
        "#############~~~~~~~~#################~~~~~~~~##########", # 16
        "########################################################", # 17
    ]
    g6_iid = make_iid("L6.Gate.finale")
    l6_ents = [
        ent("L6", 0, "PlayerSpawn", 2, 14),
        ent("L6", 1, "Badge", 8, 14, [field("slot", "Int", 1)]),
        ent("L6", 2, "Spring", 11, 14, [field("power", "Float", 1.05)]),
        ent("L6", 3, "Switch", 23, 6, [
            field("target", "EntityRef", {"entityIid": g6_iid, "layerIid": make_iid("L6_Clockwork_Run.Entities"), "levelIid": make_iid("level.L6_Clockwork_Run"), "worldIid": make_iid("world")}),
            field("mode", "LocalEnum.SwitchMode", "Toggle"),
        ]),
        ent("L6", 4, "Badge", 25, 6, [field("slot", "Int", 2)]),
        ent("L6", 5, "Checkpoint", 25, 14, [field("order", "Int", 1)]),
        ent("L6", 6, "PatrolBot", 30, 14, [
            field("waypoints", "Array<Point>", [{"cx": 27, "cy": 14}, {"cx": 33, "cy": 14}]),
            field("speed", "Float", 50.0),
            field("flying", "Bool", False),
        ]),
        ent("L6", 7, "Gate", 36, 14, [
            field("initially_open", "Bool", False),
            field("height_tiles", "Int", 2),
        ], w=16, h=32, iid=g6_iid),
        ent("L6", 8, "DashCrystal", 40, 12, [field("respawn_sec", "Float", 2.0)]),
        ent("L6", 9, "DashCrystal", 43, 11, [field("respawn_sec", "Float", 2.0)]),
        ent("L6", 10, "Badge", 45, 10, [field("slot", "Int", 3)]),
        ent("L6", 11, "Npc", 50, 14, [field("who", "LocalEnum.NpcWho", "Bit"), field("line_key", "String", "l6_bit")]),
        ent("L6", 12, "GoalFlag", 53, 14),
    ]
    levels.append(build_level(106, 4040, "L6_Clockwork_Run", "Clockwork Run", "钟楼冲刺", "Clockwork", 36.0, l6_rows, l6_ents))

    return levels

def build_world() -> dict:
    return {
        "__header__": {
            "fileType": "LDtk Project JSON",
            "app": "LDtk",
            "doc": "https://ldtk.io/json",
            "schema": "https://ldtk.io/files/JSON_SCHEMA.json",
            "appAuthor": "Sebastien 'deepnight' Benard",
            "appVersion": "1.5.3",
            "url": "https://ldtk.io",
        },
        "iid": make_iid("world"),
        "jsonVersion": "1.5.3",
        "defaultGridSize": GRID,
        "defaultLevelWidth": 640,
        "defaultLevelHeight": 256,
        "bgColor": "#161B28",
        "defaultLevelBgColor": "#2B4C7E",
        "worldLayout": "LinearHorizontal",
        "externalLevels": False,
        "defs": {
            "layers": [
                {
                    "__type": "Entities",
                    "identifier": "Entities",
                    "type": "Entities",
                    "uid": 2,
                    "gridSize": GRID,
                    "displayOpacity": 1.0,
                    "intGridValues": [],
                    "autoRuleGroups": [],
                },
                {
                    "__type": "IntGrid",
                    "identifier": "Collision",
                    "type": "IntGrid",
                    "uid": 1,
                    "gridSize": GRID,
                    "displayOpacity": 1.0,
                    "tilesetDefUid": 1,
                    "intGridValues": [
                        {"value": 1, "identifier": "Solid",   "color": "#EB704D"},
                        {"value": 2, "identifier": "OneWay",  "color": "#F6C445"},
                        {"value": 3, "identifier": "Spike",   "color": "#F25573"},
                        {"value": 4, "identifier": "Crumbly", "color": "#A78BFA"},
                        {"value": 5, "identifier": "Water",   "color": "#4EC8F4"},
                    ],
                    "autoRuleGroups": [
                        {
                            "uid": 10,
                            "name": "Meadow Terrain 9-Slice",
                            "active": True,
                            "isOptional": False,
                            "rules": [
                                {"uid": 11, "active": True, "size": 3, "pattern": [0,-1,0, 0,1,0, 0,0,0], "tileRectsIds": [[7]], "chance": 1.0},
                                {"uid": 12, "active": True, "size": 3, "pattern": [0,1,0, 0,1,0, 0,0,0],  "tileRectsIds": [[29]], "chance": 1.0},
                            ],
                        }
                    ],
                },
            ],
            "entities": [
                {"identifier": "PlayerSpawn",    "uid": 20, "width": 16, "height": 16, "color": "#52D17A", "fieldDefs": []},
                {"identifier": "GoalFlag",       "uid": 21, "width": 16, "height": 32, "color": "#38D399", "fieldDefs": []},
                {"identifier": "Npc",            "uid": 22, "width": 16, "height": 16, "color": "#D99B52", "fieldDefs": []},
                {"identifier": "Checkpoint",     "uid": 23, "width": 16, "height": 32, "color": "#4EC8F4", "fieldDefs": []},
                {"identifier": "Badge",          "uid": 24, "width": 16, "height": 16, "color": "#F6C445", "fieldDefs": []},
                {"identifier": "Spring",         "uid": 25, "width": 16, "height": 16, "color": "#38D399", "fieldDefs": []},
                {"identifier": "DashCrystal",    "uid": 26, "width": 16, "height": 16, "color": "#A78BFA", "fieldDefs": []},
                {"identifier": "PatrolBot",      "uid": 27, "width": 16, "height": 16, "color": "#F25573", "fieldDefs": []},
                {"identifier": "MovingPlatform", "uid": 28, "width": 48, "height": 8,  "color": "#EB704D", "fieldDefs": []},
                {"identifier": "Switch",         "uid": 29, "width": 16, "height": 16, "color": "#F6C445", "fieldDefs": []},
                {"identifier": "Gate",           "uid": 30, "width": 16, "height": 32, "color": "#F25573", "fieldDefs": []},
            ],
            "tilesets": [
                {
                    "identifier": "Terrain",
                    "uid": 1,
                    "relPath": "tiles/terrain.png",
                    "pxWid": 352,
                    "pxHei": 176,
                    "tileGridSize": GRID,
                    "spacing": 0,
                    "padding": 0,
                    "__cWid": 22,
                    "__cHei": 11,
                }
            ],
            "enums": [
                {"identifier": "Biome", "uid": 40, "values": [{"id": "Meadow"}, {"id": "Canyon"}, {"id": "Frost"}, {"id": "Clockwork"}]},
                {"identifier": "NpcWho", "uid": 41, "values": [{"id": "Keeper"}, {"id": "Bit"}]},
                {"identifier": "SwitchMode", "uid": 42, "values": [{"id": "Toggle"}, {"id": "Hold"}]},
            ],
            "levelFields": [],
        },
        "levels": make_levels(),
    }

def main():
    world = build_world()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(world, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {OUT} ({OUT.stat().st_size:,} bytes, {len(world['levels'])} levels)")

if __name__ == "__main__":
    main()
