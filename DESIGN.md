# Hop Relay · Design Overview

## Core Loop
1. Pick one of 6 LDtk islands (`L1_Meadow_Start` through `L6_Clockwork_Run`).
2. Run, jump (`A`), and air-dash (`B`) past spikes, patrol saws, crumbly barriers, moving platforms, and Switch → Gate circuits.
3. Touch the Goal Flag to clear the island and earn up to **3 stars** (Clear + All 3 Badges + Under Par Time).

## LDtk v1.5.3 Schema (`assets/world.ldtk`)
- **Grid**: `16×16` px tileset (`assets/tiles/terrain.png`, 352×176).
- **IntGrid (`Collision`)**:
  - `1 = Solid`, `2 = OneWay`, `3 = Spike`, `4 = Crumbly`, `5 = Water`
  - Auto-Layer tiles (`autoLayerTiles`) are pre-baked per biome (`Meadow`, `Canyon`, `Frost`, `Clockwork`) and bucketed by column (`tile_cols`) for O(1) viewport culling.
- **Entities (`Entities`)**:
  - `PlayerSpawn`, `GoalFlag`, `Npc(who, line_key)`, `Checkpoint(order)`, `Badge(slot 1..3)`, `Spring(power)`, `DashCrystal(respawn_sec)`, `PatrolBot(waypoints, speed, flying)`, `MovingPlatform(waypoints, speed, width_tiles, wait_sec)`, `Switch(target: EntityRef)`, `Gate(height_tiles, initially_open)`.
- **Level Fields**: `title_en`, `title_zh`, `biome`, `par_time_sec`.

## Cast
- **Hop (跳跳)**: Ninja-frog courier; 4 expression busts (`happy`, `focus`, `clear`, `bonk`) + full hero bust.
- **Keeper (面具叔)**: Stationmaster NPC (`calm`, `cheer`); introduces jumps/badges in L1 and Switch → Gate wiring in L4.
- **Bit (机灵豆)**: Inventor NPC (`eureka`, `proud`); introduces Air-Dash / DashCrystal in L3 and cheers at the L6 finale.
- All portraits are packed into a single 512×512 texture (`assets/portraits/cast-atlas.png`, 1 quad = 4 vertices per toast).

## Handheld & Mali-G31 Budget
- Logical viewport `320×240` drawn at exact `2×` onto the `640×480` canvas (`TEXTURE_FILTER_POINT` for pixel art, `TEXTURE_FILTER_BILINEAR` for portraits/UI).
- `rlLoadRenderBatch(24, 4096)` avoids Panfrost buffer-reuse stalls.
- Target ≤ 2,500 vertices/frame (well below the 3,500 redline); enforced by `ldtk::World::validate()` and verified via `HOP_RELAY_PROFILE=1`.
