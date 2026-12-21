# TIM2 DOS → Web (Rust/WASM/Bevy) Port Checklist

Generated from the reconstructed DOS source tree (`src/`: **179** top-level `.c` files, **82** `src/behavior/*.c` files, **40** `.asm` files = **301** source files total, plus 39 headers).

## Legend
- `[x]` — **Ported** in `rust/tim2-core/`, `rust/tim2-web/`, or `web/`
- `[~]` — **Partially Ported / Web-Adapted** (working in the web port, with specific DOS parity gaps noted)
- `[ ]` — **Not Yet Ported** (remaining work for 100% DOS feature parity)
- `[-]` — **DOS-Specific / Platform-Replaced** (16-bit DOS/VGA/EMS/IRQ/driver layer superseded by Rust, WASM, Bevy, and Web Audio)

## 1. Executive Summary

| Status | Files | Meaning |
| --- | ---: | --- |
| `[x]` Ported | **165** | Implemented and active in the web port |
| `[~]` Partial / Web-Adapted | **30** | Working with noted parity differences |
| `[ ]` Not Yet Ported | **27** | Remaining feature/parity work |
| `[-]` DOS / Platform-Replaced | **79** | Superseded by Rust/WASM/Bevy/Web Audio |
| **Total** | **301** | **100% of `src/` accounted for** |

Of the **222** game/engine modules (excluding DOS platform layers): **165** are fully ported, **30** are partially ported/web-adapted, and **27** remain unported.

### Priority Queue — Remaining Items for Full DOS Parity
1. **Audio & Music:** Music selector dialog (`musicbox.c`), SSM/MIDI score parser & sequencer (`score.c`, `seq.asm`), CD audio tracks (`cdaudio.c`, `mscdex.asm` reading `game/cd/tim2.bin`), and Professor Tim `.VOC` voice streaming (`stream.c`, `sndblock.c`, `sndentry.c`).
2. **Replays & Input Streams:** `.REC` recorder & replayer (`record.c`, `replay.c`) to play original `TOUR1..6.REC` and Head-to-Head solution replays.
3. **Player Profiles & Progression:** Multi-player Sign-In dialog (`signin.c`), in-game Preferences dialog (`userpref.c`), Bin Solved silver/gold trophy dialog (`binsolve.c`), Puzzle Title splash (`puzzdisp.c`), and `TIM.SAV` binary import/export (`progress.c`).
4. **Help & Tooltips:** Context-sensitive `HELP.RES` browser (`help.c`), delayed hover tooltips (`tooltip.c`), and Tab keyboard focus navigation (`actions.c`).
5. **Visual Polish & Edge Cases:** Wall/Pipe rounded corner & junction artwork (`corners.c`, `joints.c`, `interact.c`, `types.c`, `nearby.c`), animated Part Info & Goal previews (`info.c`, `solve.c`), Credits animated hands (`credits.c`), marching-ants selection border (`handles.c`), exact rotated polygon overlap (`overlap.c`), and multi-frame history rewind (`history.c`).
6. **Seasonal & Utility Extras:** Holiday unlock dates (`calendar.c` for parts `32, 33, 34, 65`), `duplicate_part` hotkey (`tools.c`), LZH decompression (`video/lzh.asm`), and screenshot export (`ilbm.c`, `snapshot.c`, `capture.c`).

## 2. Core Startup, Main Loop, Resources & Decoders
*Files: 36 — `[x]` 31 | `[~]` 4 | `[ ]` 1 | `[-]` 0*

- [x] `src/anim.c` — rust/tim2-core/src/res/anim.rs (`AnimAsset`) & `framebuffer.rs` (`draw_anim`) — Functions: `load_animation`, `evict_animation`, `free_animation`, `draw_anim`, `frame_end`, `anim_start`, `anim_bounds`
- [x] `src/animdraw.c` — rust/tim2-core/src/gfx/framebuffer.rs (`draw_anim` command stream) — Functions: `draw_commands`
- [x] `src/animread.c` — rust/tim2-core/src/res/anim.rs (`from_bytes`, `parse_tag_chunk`) — Functions: `animation_data`, `animation_bitmaps`
- [x] `src/animsize.c` — rust/tim2-core/src/res/anim.rs (`COMMAND_WORDS`)
- [x] `src/binio.c` — rust/tim2-core/src/res/volume.rs & `level.rs` (LE readers/writers) — Functions: `read_i8`, `read_u8`, `read_string`, `write_string`
- [x] `src/bitmap.c` — rust/tim2-core/src/res/bitmap.rs (`BitmapAsset::from_bytes`) & `framebuffer.rs` (`blit_bitmap`) — Functions: `read_bitmap`, `dispose_frames`, `count_bitmaps`, `blit_bitmap`, `release_bitmap_banks`, `expand_bitmap`, `pack_frames`, `expand_banked`, `bank_frames`
- [x] `src/bmptile.c` — rust/tim2-core/src/gfx/framebuffer.rs (`draw_backdrop`) — Functions: `tile_bitmap`
- [x] `src/chunk.c` — rust/tim2-core/src/res/volume.rs (`iter_chunks`, `find_chunk`) — Functions: `begin_chunk`, `end_chunk`
- [x] `src/config.c` — rust/tim2-core/src/res/volume.rs (`ResourceArchive::resource_cfg`) — Functions: `read_config`
- [x] `src/font.c` — rust/tim2-core/src/res/font.rs (`FontAsset::from_bytes`, `measure_text`) — Functions: `load_font`, `free_font`, `select_font`, `evict_font`, `font_height`
- [x] `src/frload.c` — rust/tim2-core/src/res/bitmap.rs (`decode_scn_frame`) — Functions: `set_format`, `free_frames`, `count_frames`, `draw_bitmap`, `draw_tile`
- [x] `src/init.c` — rust/tim2-core/src/game/assets.rs (`AssetCache::load`) — Functions: `init_game`, `cleanup_game`
- [~] `src/keymap.c` — rust/tim2-web/src/lib.rs (`key_map` hardcoded; DOS `.KBD` translation table not loaded) — Functions: `load_keymap`, `free_keymap`, `translate_key`
- [~] `src/language.c` — rust/tim2-core/src/game/engine.rs (`switch_language`) + HTML toolbar dropdown (no in-game `PREFS.ITF` dialog) — Functions: `config_step`, `save_language`, `change_language`, `list_languages`
- [~] `src/loop.c` — rust/tim2-core/src/game/engine.rs (`tick`, `on_key`, `on_mouse_*`) — event loop ported; DOS `update_turn` integrated — Functions: `setup_playfield`, `game_loop`, `update_turn`
- [x] `src/main.c` — rust/tim2-web/src/lib.rs (`start_game`) — Functions: `main`
- [x] `src/random.c` — rust/tim2-core/src/sim/world.rs (`rand_u16`) & `head2hed.rs` — Functions: `random_word`, `advance_random`
- [x] `src/resfile.c` — rust/tim2-core/src/res/volume.rs (`parse_map`, `index_volume_data`, `get`) — Functions: `open_resources`, `load_cd_data`, `close_resources`, `reset_volume`, `resource_key`, `locate_resource`, `find_entry`, `select_volume`, `seek_volume`, `lookup_file`, `open_output`, `close_output`, `resource_read`, `read_far`, `resource_seek`, `resource_tell`, `resource_start`, `volume_name`, `resource_rewind`, `read_byte`, `resource_eof`, `resource_write`, `write_byte`, `resource_setbuf`, `resource_error`, `open_descriptor`, `create_descriptor`, `close_descriptor`, `seek_descriptor`, `read_descriptor`, `game_malloc`, `game_calloc`, `game_free`, `append_tag`, `copy_tag`, `find_tag_char`
- [~] `src/startup.c` — rust/tim2-web/src/lib.rs — fixed 24Hz Bevy tick; CLI args/DOS paths replaced — Functions: `shutdown`, `parse_args`, `timer_tick`, `set_delay`, `calibrate`, `build_path`, `find_config`
- [x] `src/strtab.c` — rust/tim2-core/src/res/strings.rs (`parse_res_lines`, `parse_res_id_map`) — Functions: `init_strings`, `close_strings`, `string_table`, `load_strings`, `release_strings`, `evict_strings`, `string_count`, `find_section`, `section_size`, `get_string`, `near_string`, `find_table`
- [x] `src/sysres.c` — rust/tim2-core/src/game/assets.rs (`reload_language`) — Functions: `load_system_strings`
- [x] `src/video/bankio.asm` — rust/tim2-core/src/res/volume.rs (chunk/bank I/O) — Functions: `_save_bank
public _restore_bank
public _open_bank
public _find_chunk
public _bank_size
public _close_bank
public _is_bank`
- [x] `src/video/bmpfile.asm` — rust/tim2-core/src/res/bitmap.rs — Functions: `_read_headers
public _read_legacy_frames
public _release_frames
public expand_nibbles`
- [x] `src/video/fontdraw.asm` — rust/tim2-core/src/gfx/framebuffer.rs (`draw_text*`) — Functions: `_present_page
public _use_font
public _font_slot_height
public font_loaded
public _measure_near_text
public _measure_text
public _draw_near_text
public _draw_text
public _measure_char`
- [x] `src/video/fontfile.asm` — rust/tim2-core/src/res/font.rs — Functions: `_read_font
public _discard_font`
- [x] `src/video/lzh.asm` — rust/tim2-core/src/res/decompress.rs (`decode_lzh` Method 3 adaptive Huffman + 4096-byte LZSS window) — Functions: `_init_lzh_reader
public _decompress_lzh`
- [x] `src/video/lzw.asm` — rust/tim2-core/src/res/decompress.rs (`decode_lzw`) — Functions: `_init_lzw
public _decode_lzw
public read_run_code`
- [x] `src/video/packfile.asm` — rust/tim2-core/src/res/decompress.rs (`decompress_stream`) — Functions: `_open_sound_stream
public _close_sound_stream
public _read_sound_stream
public _sound_stream_size
public _seek_sound_stream`
- [x] `src/video/packio.asm` — rust/tim2-core/src/res/decompress.rs — Functions: `_copy_stream_bytes
public _unpack_runs
public _flush_raw
public get_stream_byte
public refill_stream
public put_stream_byte
public put_encoded_byte
public select_stream
public mode_has_read
public release_stream
public reserve_stream
public init_stream
public decode_bytes`
- [x] `src/video/scrfile.asm` — rust/tim2-core/src/res/screen.rs — Functions: `_read_legacy_screen`
- [x] `src/vqt.c` — rust/tim2-core/src/res/decompress.rs & `screen.rs` (VQT picture decoding) — Functions: `open_vqt`, `close_vqt`, `palette_color`, `draw_flipped`, `draw_tree`, `flip_x`, `flip_y`, `flip_xy`
- [x] `src/vqtdraw.c` — rust/tim2-core/src/res/screen.rs (`ScreenImage::from_bytes`) — Functions: `draw_vqt`
- [x] `src/vqtexp.c` — rust/tim2-core/src/res/decompress.rs (`decompress_stream`) — Functions: `expand_vqt`
- [x] `src/vqtfast.asm` — rust/tim2-core/src/res/decompress.rs (replaced by Rust decoder) — Functions: `_read_bits`, `tree`, `leaf`, `_copy_pixels`
- [x] `src/vqtfile.c` — rust/tim2-core/src/res/screen.rs (`ScreenImage::from_bytes`) — Functions: `read_screen`, `read_pixels`
- [x] `src/vqtleaf.c` — rust/tim2-core/src/res/bitmap.rs — Functions: `draw_leaf`

## 3. Simulation Core, Physics, Connections & Geometry
*Files: 26 — `[x]` 24 | `[~]` 2 | `[ ]` 0 | `[-]` 0*

- [x] `src/anchors.c` — rust/tim2-core/src/sim/belts_ropes.rs (`rope_chain_points`, `update_rope_endpoints`) — Functions: `init_rope`, `init_two_anchors`, `init_anchor`
- [x] `src/carry.c` — rust/tim2-core/src/sim/physics.rs (`collect_bucket_contents`, `move_bucket_contents`) — Functions: `collect_contents`, `carries_part`, `move_contents`
- [x] `src/clone.c` — rust/tim2-core/src/sim/world.rs (`spawn_part_from_bin`) — Functions: `copy_part`, `first_candidate`, `next_candidate`, `finish_part`, `size_part`
- [x] `src/connect.c` — rust/tim2-core/src/sim/belts_ropes.rs (`anchor_angle`, `update_pulleys`, `orient_pulley`, `attach_socket`, `detach_socket`) — Functions: `anchor_angle`, `update_pulleys`, `orient_pulley`, `update_belt`, `update_rope`, `attach_socket`, `detach_socket`
- [x] `src/defaults.c` — rust/tim2-core/src/sim/behaviors/mod.rs — Functions: `default_collide`, `default_update`, `default_reset`, `default_flip`, `default_resize`, `default_pull`
- [x] `src/gears.c` — rust/tim2-core/src/sim/behaviors/motors.rs (`propagate_gear`, `animate_gear`, `reset_all_gears`) — Functions: `push_right`, `push_left`, `push_down`, `push_up`, `collide_gear`, `reset_gear`, `update_gear`, `propagate_gear`, `animate_gear`
- [x] `src/geometry.c` — rust/tim2-core/src/sim/trig.rs (`rotate_vector`, `vector_angle`, `between`, `intersect_edges`) — Functions: `rotate_vector`, `vector_angle`, `between`, `intersect_edges`, `adjust_edge`
- [~] `src/history.c` — rust/tim2-core/src/sim/world.rs (`begin_run`/`end_run` snapshot) — full multi-frame rewind history not ported — Functions: `recycle_forces`, `can_pull`, `accumulate_mass`, `add_mass`, `save_frame_history`, `save_part_history`, `restore_machine`
- [x] `src/ignite.c` — rust/tim2-core/src/sim/behaviors/mod.rs (`activate_nearby`) — Functions: `activate_nearby`
- [x] `src/lasers.c` — rust/tim2-core/src/sim/behaviors/electric_light.rs (`trace_all_lasers`, `check_all_lasers`) — Functions: `init_laser`, `update_laser`, `reset_laser`, `flip_laser`, `update_mixer`, `reset_mixer`, `flip_mixer`, `draw_laser`, `laser_color`, `mark_beam`, `trace_beam`, `check_laser`, `beam_contact`, `clip_beam`, `laser_hit`, `heat_parts`
- [x] `src/lists.c` — rust/tim2-core/src/sim/world.rs (`return_part_to_bin`, `spawn_part_from_bin`) — Functions: `disconnect_belt`, `disconnect_rope`, `discard_part`, `discard_selection`, `detach_part`, `insert_part`, `return_to_bin`, `place_part`, `flag_part`
- [x] `src/motion.asm` — rust/tim2-core/src/sim/physics.rs (`step_machine`, `resolve_pair`, `resolve_container`, `resolve_incline`, `check_goals`) — Functions: `_run_machine`, `_begin_run`, `_end_run`, `_environment_forces`, `_relative_acceleration`, `_update_part_forces`, `_limit_velocity`, `_apply_acceleration`, `_integrate_position`, `_material_properties`, `_slide_contact`, `_bounce_contact`, `_collide_pair`, `_motion_delta_xy`, `_swept_bounds`, `_candidate_bounds`, `_continuous_contact`, `_travel_angle`, `_angle_quadrant`, `_classify_edge`, `_resolve_motion`, `_test_candidate_edges`, `_test_moving_edges`, `_step_machine`, `_move_part`, `_respond_to_contact`, `_goal_index`, `_reset_goal_timer`, `_check_goals`
- [~] `src/overlap.c` — rust/tim2-core/src/sim/world.rs (`check_overlap`) — AABB overlap ported; exact rotated polygon edge-crossing (`edges_cross`) simplified — Functions: `part_angle`, `allow_overlap`, `overlaps_part`, `edges_cross`, `contains_center`, `front_part`
- [x] `src/partdefs.c` — rust/tim2-core/src/sim/part_defs.rs & `part_defs_table.rs` (all 149 descriptors + 281 map)
- [x] `src/partload.c` — rust/tim2-core/src/res/part_par.rs (`from_bytes`, `mirror_outline`) — Functions: `load_part_type`, `free_part_type`, `mirror_vertices`
- [x] `src/parts.c` — rust/tim2-core/src/sim/world.rs (`spawn_created_part`, `reset_part`, `clear`) — Functions: `grow_pool`, `take_part`, `release_part`, `clear_list_c`, `clear_parts`, `release_list`, `reset_parts`, `setup_part`, `reset_part_size`, `reuse_part`, `create_part`
- [x] `src/physics.c` — rust/tim2-core/src/sim/physics.rs & `belts_ropes.rs` — Functions: `vertex_angles`, `mark_moving_part`, `belt_partner`, `rope_direction`, `link_slot`, `rope_partner`, `rope_length`, `rope_slack`, `set_velocity`, `motion_delta`
- [x] `src/pick.c` — rust/tim2-core/src/sim/world.rs (`hit_test`) & `engine.rs` (belt hub picking) — Functions: `reverse_rope`, `hit_part`, `pointer_distance_sq`, `pick_part`, `pick_anchor`
- [x] `src/pipes.c` — rust/tim2-core/src/sim/behaviors/mechanical.rs (`enter_pipe`, `pipe_direction`, `pipe_ends`, `next_pipe`) — Functions: `enter_pipe`, `pipe_ends`, `pipe_direction`, `next_pipe`, `leave_pipe`
- [x] `src/rectvert.c` — rust/tim2-core/src/sim/part.rs (`set_rect_vertices`) & `world.rs` — Functions: `rectangle_vertices`, `inset_vertices`, `resize_rectangle`
- [x] `src/rolling.c` — rust/tim2-core/src/sim/behaviors/mod.rs (`update_ball`) & `physics.rs` (`environment_forces`, `relative_acceleration`) — Functions: `init_material`, `reset_material`, `roll_material`, `reset_ball`, `roll_ball`, `roll_small_ball`, `idle_animation`, `damp_velocity`, `rolling_frames`
- [x] `src/search.c` — rust/tim2-core/src/sim/world.rs (`find_in_box`) — Functions: `find_neighbors`, `use_default_bounds`, `find_in_box`, `find_on_line`, `find_contacts`
- [x] `src/table.c` — rust/tim2-core/src/sim/part_defs.rs (`build_runtime_part_types`) — Functions: `reset_level`, `prepare_all`, `prepare_entry`, `clear_all`, `clear_entry`
- [x] `src/tension.c` — rust/tim2-core/src/sim/belts_ropes.rs (`constrain_ropes`) — Functions: `constrain_rope`, `rope_vector`
- [x] `src/trig.c` — rust/tim2-core/src/sim/trig.rs & `trig_table.rs` — Functions: `trig_x`, `trig_y`, `angle16`, `atan_lookup`, `signed_product`
- [x] `src/walls.c` — rust/tim2-core/src/sim/world.rs (`resize_part_to_edge`) & `part_defs.rs` — Functions: `init_wall`, `wall_vertices`, `resize_wall`, `flip_wall`

## 4. Part Behavior Modules (`src/behavior/*.c` — all 82 files)
*Files: 82 — `[x]` 79 | `[~]` 3 | `[ ]` 0 | `[-]` 0*

- [~] `src/behavior/effects.c` — Explosion / heat / global effects → rust/tim2-core/src/sim/behaviors/mod.rs (`apply_effects`, `activate_nearby`) (Core explosion/heat effects ported; verify per-effect radius & chain timing parity) — Functions: `set_effect_box`, `apply_effects`, `apply_effect`
- [x] `src/behavior/type107.c` — Electric Mixer (type `107`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `update_107`
- [x] `src/behavior/type108.c` — Leaky Bucket (type `108`) → rust/tim2-core/src/sim/behaviors/ropes_levers.rs — Functions: `reset_108`, `update_108`, `draw_108`, `pull_108`
- [x] `src/behavior/type109.c` — Blimp (type `109`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `reset_109`, `update_109`, `collide_109`, `helper_a80c`, `helper_a8c9`
- [x] `src/behavior/type11.c` — Laundry Basket (type `11`) → rust/tim2-core/src/sim/behaviors/ropes_levers.rs — Functions: `reset_11`, `draw_11`, `pull_11`
- [x] `src/behavior/type116.c` — Pinball Flipper (type `116`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_116`, `reset_116`, `update_116`, `flip_116`, `helper_ab56`
- [x] `src/behavior/type117.c` — Pool Cue (type `117`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_117`, `reset_117`, `update_117`, `flip_117`, `helper_aec5`
- [x] `src/behavior/type119.c` — Pool Table Pocket (type `119`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_119`, `reset_119`, `flip_119`
- [x] `src/behavior/type12.c` — Curie Cat (type `12`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `reset_12`, `collide_12`, `update_12`, `flip_12`, `bounds_type_12`
- [x] `src/behavior/type120.c` — Electrical Outlet (type `120`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `reset_120`, `update_120`
- [x] `src/behavior/type121.c` — Vine Tile (type `121`) → rust/tim2-core/src/gfx/render.rs (`draw_tiled_backdrop`, `draw_part`) (Also 2D resize in `world.rs` & 44-color picker in `engine.rs` for type 127) — Functions: `resize_121`, `draw_121`
- [x] `src/behavior/type127.c` — Color Block (type `127`) → rust/tim2-core/src/gfx/render.rs (`draw_tiled_backdrop`, `draw_part`) (Also 2D resize in `world.rs` & 44-color picker in `engine.rs` for type 127) — Functions: `resize_127`, `draw_127`
- [x] `src/behavior/type13.c` — Jack-in-the-box (type `13`) → rust/tim2-core/src/sim/behaviors/motors.rs — Functions: `reset_13`, `update_13`, `flip_13`, `speed_for_mass_13`
- [x] `src/behavior/type136.c` — Message Computer (type `136`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `create_136`, `collide_136`, `reset_136`, `draw_136`
- [x] `src/behavior/type137.c` — Egg Timer (type `137`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_137`, `reset_137`, `update_137`, `speed_for_mass_137`
- [x] `src/behavior/type138.c` — Candle (type `138`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `reset_138`, `update_138`
- [x] `src/behavior/type148.c` — Laser Detector (type `148`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `update_148`, `reset_148`
- [x] `src/behavior/type15.c` — Fish Tank (type `15`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `reset_15`, `collide_15`, `update_15`, `activate_15`
- [x] `src/behavior/type16.c` — Bike Pump (type `16`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_16`, `reset_16`, `flip_16`, `update_16`
- [x] `src/behavior/type17.c` — Bucket (type `17`) → rust/tim2-core/src/sim/behaviors/ropes_levers.rs — Functions: `reset_17`, `draw_17`, `pull_17`
- [x] `src/behavior/type18.c` — Cannon (type `18`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `reset_18`, `update_18`, `flip_18`
- [x] `src/behavior/type19.c` — Dynamite (type `19`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_19`, `reset_19`, `update_19`, `flip_19`, `detonate_19`
- [x] `src/behavior/type20.c` — Phazer pulse (type `20`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_20`, `reset_20`, `update_20`
- [x] `src/behavior/type21.c` — Electric Switch & Outlet (type `21`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `collide_21`, `reset_21`, `update_21`, `flip_21`
- [x] `src/behavior/type22.c` — Remote Control (type `22`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_22`, `reset_22`, `update_22`, `pull_22`
- [x] `src/behavior/type23.c` — Boat Cleat (type `23`) → rust/tim2-core/src/sim/behaviors/ropes_levers.rs — Functions: `reset_23`, `update_23`, `flip_23`
- [x] `src/behavior/type24.c` — Electric Fan (type `24`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `reset_24`, `update_24`, `flip_24`
- [x] `src/behavior/type25.c` — Flashlight (type `25`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `collide_25`, `reset_25`, `update_25`, `flip_25`
- [x] `src/behavior/type26.c` — Generator (type `26`) → rust/tim2-core/src/sim/behaviors/motors.rs — Functions: `collide_26`, `reset_26`, `update_26`
- [x] `src/behavior/type27.c` — Captain Z Super Phazer (type `27`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `set_anchor_27`, `update_27`, `create_27`, `reset_27`, `flip_27`, `pull_27`
- [x] `src/behavior/type29.c` — Lava Lamp (type `29`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `reset_29`, `update_29`, `pull_29`
- [x] `src/behavior/type3.c` — Tipsy Trailer (type `3`) → rust/tim2-core/src/sim/behaviors/ropes_levers.rs — Functions: `collide_3`, `reset_3`, `flip_3`, `update_3`, `pull_3`, `helper_06bb`, `speed_for_mass_3`, `helper_081d`
- [x] `src/behavior/type30.c` — Magnifying Glass (type `30`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `update_30`, `flip_30`, `helper_385b`, `draw_30`
- [x] `src/behavior/type31.c` — Mandrill Motor (type `31`) → rust/tim2-core/src/sim/behaviors/motors.rs — Functions: `collide_31`, `reset_31`, `update_31`, `flip_31`, `pull_31`
- [x] `src/behavior/type32.c` — Boris the Bat (type `32`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `reset_32`, `collide_32`, `update_32`
- [x] `src/behavior/type33.c` — Cupid (type `33`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `reset_33`, `collide_33`, `update_33`
- [x] `src/behavior/type34.c` — Santa Claus (type `34`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `reset_34`, `update_34`
- [x] `src/behavior/type35.c` — Boxing Glove (type `35`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_35`, `update_35`, `reset_35`, `flip_35`, `speed_for_mass_35`
- [x] `src/behavior/type36.c` — Rocket (type `36`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `update_36`, `reset_36`, `flip_36`
- [x] `src/behavior/type37.c` — Hedge Trimmers (type `37`) → rust/tim2-core/src/sim/behaviors/ropes_levers.rs — Functions: `collide_37`, `reset_37`, `update_37`, `flip_37`, `draw_37`, `draw_77`, `helper_4a91`
- [x] `src/behavior/type38.c` — Solar Panel (type `38`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `reset_38`, `update_38`
- [x] `src/behavior/type39.c` — Springboard (type `39`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_39`, `reset_39`, `update_39`
- [x] `src/behavior/type4.c` — Balloon (type `4`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `reset_4`, `collide_4`, `update_4`, `pull_4`
- [x] `src/behavior/type40.c` — Pinwheel (type `40`) → rust/tim2-core/src/sim/behaviors/motors.rs — Functions: `reset_40`, `update_40`, `flip_40`
- [x] `src/behavior/type41.c` — explosion (type `41`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `update_41`, `speed_for_mass_41`, `helper_570a`
- [x] `src/behavior/type42.c` — Newton Mouse (type `42`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `collide_42`, `reset_42`, `update_42`, `flip_42`, `bounds_type_42`
- [x] `src/behavior/type45.c` — Aladdin's Lamp (type `45`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `reset_45`, `update_45`
- [~] `src/behavior/type47.c` — Curved Pipe Wall (type `47`) → rust/tim2-core/src/sim/behaviors/mod.rs (Review edge-case behavior parity) — Functions: `reset_47`, `flip_47`
- [x] `src/behavior/type5.c` — Conveyor Belt (type `5`) → rust/tim2-core/src/sim/behaviors/motors.rs — Functions: `create_8`, `create_5`, `reset_5`, `collide_5`, `update_5`, `resize_5`
- [x] `src/behavior/type50.c` — Electric Motor (type `50`) → rust/tim2-core/src/sim/behaviors/motors.rs — Functions: `update_50`, `reset_50`, `flip_50`
- [x] `src/behavior/type51.c` — Vacuum (type `51`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_51`, `reset_51`, `update_51`, `flip_51`, `speed_for_mass_51`, `helper_66a3`
- [x] `src/behavior/type53.c` — Thumb Tack (type `53`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_53`, `reset_53`, `flip_53`, `orientation_53`
- [x] `src/behavior/type54.c` — Mel Schlemming (type `54`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `collide_54`, `reset_54`, `update_54`, `flip_54`, `turn_type_54`
- [x] `src/behavior/type55.c` — Remote Control Explosives (type `55`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_55`, `reset_55`, `update_55`, `activate_55`
- [x] `src/behavior/type57.c` — Large Curved Pipe (type `57`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_57`, `reset_57`, `flip_57`
- [x] `src/behavior/type58.c` — Mel's House (type `58`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `create_58`, `update_58`
- [x] `src/behavior/type59.c` — Super Ball (type `59`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_59`, `reset_59`, `update_59`
- [x] `src/behavior/type6.c` — Mouse Motor (type `6`) → rust/tim2-core/src/sim/behaviors/motors.rs — Functions: `reset_6`, `collide_6`, `update_6`, `flip_6`, `activate_6`, `bounds_type_6`
- [x] `src/behavior/type61.c` — Alligator (type `61`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `collide_61`, `reset_61`, `update_61`, `flip_61`
- [x] `src/behavior/type62.c` — Coffee Pot (type `62`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `reset_62`, `flip_62`, `update_62`, `speed_for_mass_62`
- [x] `src/behavior/type64.c` — Pinball Bumper (type `64`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_64`, `update_64`
- [x] `src/behavior/type65.c` — Leprechaun (type `65`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `collide_65`, `update_65`
- [x] `src/behavior/type66.c` — Mouse Hole (type `66`) → rust/tim2-core/src/sim/behaviors/creatures.rs — Functions: `reset_66`, `update_66`
- [x] `src/behavior/type67.c` — Can Opener (type `67`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `reset_67`, `update_67`
- [x] `src/behavior/type69.c` — Anti-Gravity Pad (type `69`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `update_69`
- [x] `src/behavior/type70.c` — Missile (type `70`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_70`, `update_70`, `reset_70`, `flip_70`, `helper_8309`, `release_70`
- [~] `src/behavior/type71.c` — Boxes (type `71`) → rust/tim2-core/src/gfx/render.rs (`draw_part` layer pair) (2-layer box rendering ported; `reset_71` container physics uses generic container solver) — Functions: `reset_71`, `draw_71`
- [x] `src/behavior/type72.c` — Peg (type `72`) → rust/tim2-core/src/sim/behaviors/ropes_levers.rs — Functions: `update_72`, `reset_72`, `pull_72`
- [x] `src/behavior/type73.c` — Trap Door (type `73`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_73`, `reset_73`, `flip_73`, `update_73`
- [x] `src/behavior/type74.c` — Nitroglycerine (type `74`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_74`, `update_74`, `reset_74`, `activate_74`
- [x] `src/behavior/type75.c` — Match-on-a-Spring (type `75`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `reset_75`, `update_75`, `flip_75`, `pull_75`
- [x] `src/behavior/type78.c` — Flint & Tinder (type `78`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_78`, `reset_78`, `update_78`
- [x] `src/behavior/type79.c` — Hot Air Balloon (type `79`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `collide_79`, `reset_79`, `update_79`, `pull_79`
- [x] `src/behavior/type80.c` — Fireworks (type `80`) → rust/tim2-core/src/sim/behaviors/air_fire.rs — Functions: `reset_80`, `update_80`
- [x] `src/behavior/type81.c` — Toaster (type `81`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `collide_81`, `reset_81`, `flip_81`, `update_81`, `speed_for_mass_81`
- [x] `src/behavior/type88.c` — Accelerator Tube (type `88`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_88`, `reset_88`, `update_88`, `flip_88`
- [x] `src/behavior/type89.c` — Trans-Roto-Matic (type `89`) → rust/tim2-core/src/sim/behaviors/motors.rs — Functions: `collide_89`, `reset_89`, `flip_89`, `pull_89`, `update_89`
- [x] `src/behavior/type90.c` — Roto-Trans Converter (type `90`) → rust/tim2-core/src/sim/behaviors/motors.rs — Functions: `reset_90`, `flip_90`, `update_90`, `pull_90`
- [x] `src/behavior/type94.c` — Angled Mirror (type `94`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `reset_94`, `flip_94`
- [x] `src/behavior/type96.c` — Laser-Activated Plug (type `96`) → rust/tim2-core/src/sim/behaviors/electric_light.rs — Functions: `reset_96`, `update_96`
- [x] `src/behavior/type97.c` — Large Pipes (type `97`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_97`, `reset_97`, `resize_97`
- [x] `src/behavior/type98.c` — T-Connector (type `98`) → rust/tim2-core/src/sim/behaviors/mechanical.rs — Functions: `collide_98`, `reset_98`

## 5. Playfield Rendering, Sprites, Handles & Junctions
*Files: 18 — `[x]` 9 | `[~]` 4 | `[ ]` 5 | `[-]` 0*

- [x] `src/backdrop.c` — rust/tim2-core/src/gfx/framebuffer.rs (`draw_backdrop`) — Functions: `open_backdrop`, `close_backdrop`, `draw_backdrop`
- [x] `src/border.c` — rust/tim2-core/src/gfx/framebuffer.rs (`draw_bevel_box`, `draw_border_style`) — Functions: `draw_panel`
- [ ] `src/corners.c` — Not ported — type 118 pool/wall 32px rounded corner artwork — Functions: `update_corners`, `draw_corners`, `mark_selected_corners`, `corners_hit`, `mark_corners`
- [~] `src/defstyle.c` — Default text callback table replaced by direct Rust methods
- [~] `src/fxstyle.c` — Shadow/embossed styles covered by `draw_text_shadow`
- [~] `src/handles.c` — rust/tim2-core/src/game/engine.rs (`draw_edit_handles` using `HANDLES.ANM`) — static start frames; marching-ants border animation (`draw_border` phase) simplified — Functions: `draw_border`, `draw_handles`, `refresh_screen`
- [ ] `src/interact.c` — Not ported — junction callback dispatcher for `flags3 & 0x2000` parts — Functions: `update_joints`, `draw_joints`, `mark_selected_joints`, `joints_hit_region`, `mark_joints`
- [ ] `src/joints.c` — Not ported — perpendicular 16px wall/tile junction frames — Functions: `update_tile_joints`, `draw_tile_joints`, `mark_selected_tiles`, `tile_joints_hit`, `mark_tile_joints`, `hits_region`
- [ ] `src/nearby.c` — Not ported — `draw_joint` / `collect_neighbors` junction art — Functions: `draw_joint`, `collect_neighbors`
- [x] `src/preview.c` — rust/tim2-core/src/game/engine.rs (drag ghost preview from Parts Bin) — Functions: `draw_preview`
- [x] `src/render.c` — rust/tim2-core/src/gfx/render.rs (`render_world`, 9 depth layers) — Functions: `draw_parts`, `draw_outline`, `clear_layers`, `queue_selection`, `queue_part`, `render_layers`
- [x] `src/shade.c` — rust/tim2-core/src/gfx/framebuffer.rs (`stipple_rect`) — Functions: `stipple_rect`
- [x] `src/sprites.c` — rust/tim2-core/src/gfx/render.rs (`draw_part`, `draw_tiled_part`, `draw_tiled_backdrop`) & `framebuffer.rs` (`stroke_curve`, `draw_rope_line`) — Functions: `stroke_curve`, `draw_line`, `stroke_line`, `draw_clipped`, `draw_part`, `draw_belt`, `draw_rope`, `draw_tiled_part`, `draw_sprite`
- [~] `src/style.c` — Basic style colors in `framebuffer.rs`; full style registry table not needed — Functions: `register_style`, `remove_style`, `find_style`
- [x] `src/textdraw.c` — rust/tim2-core/src/gfx/framebuffer.rs (`draw_text*`) — Functions: `default_text_draw`, `default_caret`, `default_char_width`, `default_char_height`, `default_width`, `default_height`
- [x] `src/textfx.c` — rust/tim2-core/src/gfx/framebuffer.rs (`draw_text_shadow`) — Functions: `init_text_styles`, `draw_shadow`, `draw_highlight`
- [x] `src/textlay.c` — rust/tim2-core/src/gfx/framebuffer.rs (`draw_text_wrapped`, `wrap_text`) — Functions: `draw_text_box`, `draw_caret`, `layout_text`, `measure_word`, `text_width`, `text_height`, `caret_bounds`, `text_at_point`, `full_line_count`
- [ ] `src/types.c` — Not ported — `uses_tile_joints` helper (used by `joints.c`) — Functions: `uses_tile_joints`

## 6. Game Modes, Menus, Editor, Dialogs & Overlays
*Files: 34 — `[x]` 13 | `[~]` 9 | `[ ]` 12 | `[-]` 0*

- [ ] `src/binsolve.c` — Not ported — silver trophy cup per completed bin & gold cup for all 6 bins (`BINSOLVE.ITF`/`ANM`) — Functions: `show_bin_solved`, `bin_solved_event`
- [ ] `src/calendar.c` — Not ported — seasonal date check (`init_holidays` unlocking parts `32, 33, 34, 65` only on holidays; currently always enabled in Workshop) — Functions: `in_playfield`, `show_pointer`, `hide_pointer`, `init_holidays`
- [ ] `src/capture.c` — Not ported — offscreen page capture helper for ILBM/modal fade — Functions: `capture_screen`
- [~] `src/credits.c` — rust/tim2-core/src/game/engine.rs (`render_credits` from `CREDITS.RES`) — animated hands beside scrolling text not ported — Functions: `credits`, `credits_event`, `scroll_credits`, `draw_credits`, `animate_hands`
- [x] `src/dosreq.c` — rust/tim2-core/src/game/editor.rs (`FileDialog`: Custom `localStorage`, Built-in 206 puzzles, Save/Load/Delete/Export/Import `.LEV`) — Functions: `file_dialog`, `open_file_box`, `close_file_box`, `resize_file_box`, `file_event`, `list_levels`, `file_input`, `draw_files`, `draw_file_path`, `browse_folder`, `load_selection`, `save_selection`, `center_file_box`, `suggest_filename`, `file_error`, `file_spec`, `create_folder`
- [x] `src/edit.c` — rust/tim2-core/src/game/engine.rs (`draw_edit_handles`, belt range/active checks) — Functions: `select_default_cursor`, `show_wait_cursor`, `restore_cursor`, `set_edit_cursor`, `part_handles`, `part_bounds`, `hit_handle`, `belt_in_range`, `belt_active`
- [x] `src/goalbar.c` — rust/tim2-core/src/game/engine.rs (Bottom Goal Bar + live Head-to-Head scoreboard/clock/END TURN) — Functions: `init_goal_bar`, `close_goal_bar`, `draw_goal_widget`, `update_digit`, `update_scoreboard`, `set_player_banner`, `refresh_turn_clock`, `edit_goal`, `paint_goal_bar`
- [x] `src/gravity.c` — rust/tim2-core/src/game/engine.rs (Environment dialog: Gravity 0..512, Air 0..128 locked in Puzzle Mode, BG color 1..15) — Functions: `show_gravity_box`, `gravity_event`, `gravity_slider`, `draw_swatch`
- [x] `src/head2hed.c` — rust/tim2-core/src/game/head2hed.rs (Setup, names, odd match length 1..9, 10..90s timers, turn quotas, Round/Match Win modals) — Functions: `setup_match`, `match_event`, `setup_digit`, `refresh_setup`, `show_match_result`
- [ ] `src/help.c` — Not ported — context-sensitive Help dialog (`HELP.RES`) & interactive tutorial step tracking — Functions: `reset_tutorial`, `mark_tutorial_step`, `show_help`, `help_event`, `setup_help`, `pick_help_topic`, `set_help_topic`, `find_help_topic`, `check_help_target`, `tutorial_text`, `count_help_parts`, `save_tutorial`
- [~] `src/hintbox.c` — rust/tim2-core/src/game/editor.rs (`HintLockDialog`, up to 8 hints + markers) — Professor Tim voice replay on hints not ported — Functions: `read_hints`, `register_hint`, `write_hints`, `clear_hints`, `add_hint`, `delete_hint`, `draw_hint_handles`, `show_hint_box`, `confirm_delete_hint`, `hint_event`, `hint_handle`, `hint_input`, `save_hint`, `count_hints`, `show_hints`, `hide_hints`, `hints_visible`, `move_hint`, `hint_voice_event`
- [x] `src/htlock.c` — rust/tim2-core/src/game/editor.rs (`HintLockDialog` Lock All / Unlock All) — Functions: `show_hint_lock_box`, `hint_lock_event`
- [ ] `src/ilbm.c` — Not ported — saving playfield screenshots as Amiga/DOS `.ILBM`/`.LBM` — Functions: `save_ilbm`, `ilbm_header`, `ilbm_palette`, `ilbm_body`, `iff_long`, `iff_word`, `iff_byte`, `iff_write`
- [~] `src/info.c` — rust/tim2-core/src/game/engine.rs (`render_part_info_modal` via `INFO.RES`) — uses static bin icon instead of live animated preview — Functions: `show_part_info`, `info_event`, `draw_info_preview`, `update_info_preview`
- [~] `src/intro.c` — rust/tim2-core/src/game/engine.rs (`IntroSierra`, `IntroTitle`) — renders `SIERRA.SCR` & `TITLE.SCR`; animated intro fade/sound timing simplified — Functions: `sierra_intro`, `title_intro`
- [x] `src/level.c` — rust/tim2-core/src/res/level.rs (`from_bytes`, `to_bytes` v0x0113) & `world.rs` (`load_level`, `export_level_data`) — Functions: `part_number`, `numbered_part`, `allocate_parts`, `read_part`, `read_part_list`, `read_level`, `write_part`, `write_part_list`, `write_part_count`, `write_level`, `advance_level`, `load_level`, `save_level`, `is_level`, `setup_puzzle`, `setup_editor`, `read_level_text`
- [x] `src/loadsave.c` — rust/tim2-core/src/game/editor.rs (`FileDialog` LOAD/SAVE tabs directly combined) — Functions: `choose_load_save`, `loadsave_event`
- [x] `src/menu.c` — rust/tim2-core/src/game/engine.rs (`render_main_menu`, `handle_menu_click`, `MAINMENU.ITF`/`ANM` + `DESCRIPT.RES`) — Functions: `menu_background`, `show_menu`, `menu_event`, `track_menu_help`, `draw_menu_help`
- [x] `src/panel.c` — rust/tim2-core/src/game/engine.rs (Left Control Panel) & `editor.rs` (`toggle_test_puzzle`, bulk lock/unlock) — Functions: `show_panel`, `hide_panel`, `close_panel`, `panel_event`, `lock_parts`, `unlock_parts`, `set_panel_toggle`
- [x] `src/partbin.c` — rust/tim2-core/src/game/engine.rs (Parts Bin with `ICONS1..10.BMP`, `FG`/`BG` scenery picker, `ON`/`OFF` toggle) — Functions: `open_bin`, `close_bin`, `earlier_type`, `configure_bin`, `bin_event`, `reset_view`, `bin_input`, `draw_bin`, `can_pick_from_bin`, `commit_bin_pick`, `remember_bin_pick`, `part_icon`, `bin_shortcut`
- [~] `src/profesor.c` — rust/tim2-core/src/game/tour.rs (`PROFESOR.ANM`, `PROFESR1..3.BMP`, `PROFESOR.RES` walkthrough) — CD voice cue lip-sync not ported — Functions: `open_professor`, `close_professor`, `professor_loaded`, `draw_professor`, `professor_event`, `finish_voice`, `play_voice`, `stop_professor`, `load_voice`
- [x] `src/progpart.c` — rust/tim2-core/src/game/engine.rs (`render_prog_part_modal` via `PROGPART.RES`, `CHOICE_COLORS` 44-color grid, `27`/`87`/`127`/`136`) — Functions: `program_part`, `program_event`, `init_choices`, `apply_choice`, `update_choice`, `draw_choice`, `choice_slider`
- [~] `src/progress.c` — rust/tim2-core/src/game/engine.rs (`export_progress`/`import_progress` in `localStorage`) — `TIM.SAV` binary import/export & multi-player profiles not ported — Functions: `new_progress`, `load_progress`, `save_progress`, `valid_progress`, `next_puzzle`, `record_solution`, `puzzle_status`, `puzzle_number`, `current_bin`, `puzzle_index`, `unsolved_count`, `unlock_puzzles`, `system_id`, `check_system_id`, `puzzle_name`, `bin_solved`, `bin_size`, `progress_defaults`, `read_player_name`, `unused_save_path`, `player_name`, `last_player`, `remember_player`, `puzzle_solved`, `use_guest`, `is_guest`
- [ ] `src/puzzdisp.c` — Not ported — animated Puzzle Title / bin artwork splash & intro voice before each puzzle — Functions: `show_puzzle_title`, `puzzle_title_event`, `draw_puzzle_title`
- [ ] `src/record.c` — Not ported — recording raw 640x480 input stream to `.REC` files — Functions: `set_recording`, `record_input`
- [ ] `src/replay.c` — Not ported — replaying DOS `.REC` input files (`TOUR1..6.REC` & H2H solution replays) — Functions: `set_replay`, `replay_input`
- [ ] `src/signin.c` — Not ported — multi-player Sign-In profile selector (`SIGNIN.ITF`, `SIGN_IN.ANM`); single `localStorage` save used — Functions: `open_signin`, `list_players`, `signin_event`, `player_input`, `sign_in`, `draw_players`
- [ ] `src/snapshot.c` — Not ported — numbered screenshot trigger — Functions: `snapshot`
- [~] `src/solve.c` — rust/tim2-core/src/game/editor.rs (`GoalEditor` + drag-area picker, `count`, `delay`, `frame_first/last`) — live goal animation preview (`draw_goal_preview`) not ported — Functions: `edit_goals`, `solve_event`, `change_goal`, `add_goal`, `remove_goal`, `clear_goals`, `read_goals`, `write_goals`, `select_area`, `setup_goals`, `update_goal_controls`, `draw_goal_label`, `has_goals`, `preview_event`, `draw_goal_preview`, `can_explode`, `setup_goal_preview`, `goal_frame`, `remap_goal`, `find_goal_column`, `override_frame`, `set_advanced_goals`, `advanced_goals`
- [x] `src/solved.c` — rust/tim2-core/src/game/engine.rs (Puzzle Solved banner with Next / Replay & SFX `3617`) — Functions: `show_puzzle_solved`, `solved_event`
- [~] `src/tools.c` — rust/tim2-core/src/game/engine.rs & `world.rs` — move/flip/rotate/resize/lock/z-order/belt/rope ported; `duplicate_part` hotkey not yet wired — Functions: `reset_tools`, `handle_tools`, `preview_outside`, `drag_selection`, `drag_belt`, `drag_rope`, `drag_part`, `drag_keys`, `start_drag`, `remove_current_part`, `flip_horizontal`, `flip_vertical`, `rotate_part`, `resize_selection`, `resize_left`, `resize_right`, `resize_top`, `resize_bottom`, `can_edit_part`, `remember_turn_edit`, `finish_turn_edit`, `duplicate_part`
- [ ] `src/tooltip.c` — Not ported — delayed hover tooltips on playfield/panel widgets — Functions: `load_tooltips`, `release_tooltips`, `update_tooltip`, `draw_tooltip`, `reset_tooltip`, `show_tooltips`
- [~] `src/tour.c` — rust/tim2-core/src/game/tour.rs (`TOUR.ITF`, `SIGN_IN.BMP`, 6 interactive live-demo tours) — uses scripted demos rather than raw `TOUR1..6.REC` replay — Functions: `show_tour`, `tour_event`, `tour_input`, `draw_tour`
- [ ] `src/userpref.c` — Not ported — in-game Preferences dialog (`PREFS.ITF`) for sound/music/language/speed — Functions: `show_preferences`, `open_preferences`, `preference_event`

## 7. UI Widget & Event Toolkit
*Files: 15 — `[x]` 7 | `[~]` 7 | `[ ]` 1 | `[-]` 0*

- [ ] `src/actions.c` — Not ported — Tab-order keyboard focus navigation across dialog widgets — Functions: `widget_order`, `clear_order`, `move_focus`, `focus_default`, `cancel_widget`, `in_tab_order`
- [~] `src/adjust.c` — Fixed 640x480 layout; dynamic widget repositioning not needed — Functions: `adjust_widgets`
- [~] `src/buttons.c` — Hitboxes & bevel buttons in `engine.rs` (custom widget framework replaced) — Functions: `bind_widget`, `custom_event`, `draw_custom`, `init_button`, `button_event_handler`
- [~] `src/classes.c` — Replaced by Rust enums & structs
- [x] `src/cursors.c` — rust/tim2-core/src/game/assets.rs (`cursor_points` from `CURSOR.RES`) & `engine.rs` (`draw_cursor`)
- [~] `src/dialog.asm` — Modal dialogs rendered procedurally in Rust (`show_gravity`, `info_part`, `prog_part`, `edit_modal`, `h2h_modal`, `tour_overlay`) — Functions: `_load_dialog_resources`, `_release_dialog_resources`, `_notify_control`, `_wait_dialog`, `_dialog_event`, `_control_text`, `_load_control`, `_paint_editor`, `_paint_control`, `_paint_underlay`, `_show_dialog`, `_nearest_root`, `_close_dialog`, `_clear_widget_damage`, `_run_dialog`, `_disable_group`, `_enable_group`, `_set_default_widget`
- [x] `src/editbox.c` — rust/tim2-core/src/game/engine.rs (`on_char`, `on_backspace`, `is_text_input_active`) + `tim2-web` — Functions: `init_edit`, `edit_event`, `draw_edit`, `get_edit_text`, `set_edit_text`, `set_edit_font`
- [x] `src/frame.c` — rust/tim2-web/src/lib.rs (`tick_and_upload`, Web Audio drain) — Functions: `finish_frame`
- [~] `src/iface.c` — rust/tim2-core/src/res/iface.rs (`InterfaceAsset::from_bytes`) — loads `.ITF` widgets; custom modals drawn procedurally in Rust — Functions: `load_interface`, `unload_interface`, `widget_bounds`, `set_widget_frame`, `draw_widget_frame`
- [x] `src/input.c` — rust/tim2-web/src/lib.rs (`handle_pointer_and_keys`) & `engine.rs` — Functions: `poll_input`, `wait_release`
- [~] `src/movewin.c` — Centered modal coords used directly — Functions: `move_interface`
- [x] `src/tags.c` — rust/tim2-core/src/res/volume.rs & `anim.rs` (`parse_tag_chunk`) — Functions: `init_events`, `close_events`, `add_tag`, `remove_tag`, `tag_text`, `tag_name`, `tag_id`, `clear_tags`, `read_tags`, `write_tags`, `tag_names`, `find_tag_group`, `find_tag`
- [x] `src/toggle.c` — Toggle states rendered in `engine.rs`/`editor.rs` (`FG`/`BG`, `ON`/`OFF`, `HINT`, `TEST`) — Functions: `toggle_event`, `set_toggle`
- [x] `src/widget.c` — rust/tim2-core/src/game/engine.rs (`draw_edit_handles`) — Functions: `draw_widget_handle`
- [~] `src/widgets.c` — Handled procedurally per screen/modal in `engine.rs`/`editor.rs`/`head2hed.rs`/`tour.rs` — Functions: `add_widget`, `remove_widget`, `find_widget`, `enable_widget`, `clear_widget_flags`, `set_widget_dirty`, `dispatch_events`, `draw_widgets`, `next_widget`, `find_group`, `position_caret`, `regroup_widgets`

## 8. Audio, Music Sequencer & CD Voice Streaming
*Files: 11 — `[x]` 2 | `[~]` 1 | `[ ]` 8 | `[-]` 0*

- [x] `src/cdaudio.c` — rust/tim2-core/src/res/audio_bank.rs (`CdAudioState`, `parse_cue_tracks`, `cd_track_for_sound_id`) + `vite.config.ts` Range streaming of `game/cd/tim2.bin` — Functions: `init_cd`, `stop_cd`, `cd_drive`, `cd_play`, `cd_pause`, `cd_state`, `update_cd`, `cd_busy`
- [x] `src/mscdex.asm` — `web/main.ts` (`initCdCue`, `__tim2PlayCdTrack`, `__tim2StopCdTrack`, HTTP 206 Range streaming of `game/cd/tim2.bin` Red Book PCM) — Functions: `_mscdex_drive`, `_mscdex_play`, `_mscdex_stop`, `_mscdex_playing
public _track_start`, `_track_length`, `_audio_position`, `_head_position`, `_restart_track`
- [x] `src/musicbox.c` — rust/tim2-core/src/game/musicbox.rs (`MusicBoxState`, `render_music_box`, `handle_music_box_click`, `MUSIC.RES`/`SOUND.RES`/`VOLUME_STEPS`) — Functions: `show_music_box`, `music_event`, `draw_sound_name`, `init_sound_toggle`, `update_volume_bar`
- [x] `src/playback.c` — rust/tim2-core/src/game/engine.rs (`drain_sounds`, `drain_cd_commands`) + `web/main.ts` (PCM SFX + CD music + master volume) — Functions: `play_sound`, `halt_sound`, `sound_enabled`, `sound_volume`, `sound_position`, `sound_state`, `queue_enabled`
- [x] `src/queue.c` — rust/tim2-core/src/game/engine.rs (`drain_sounds` dedup) + `web/main.ts` (cooldown + 4-voice polyphony cap) — Functions: `enqueue_sound`, `clear_sound_queue`, `process_sounds`, `sound_priority`
- [x] `src/score.c` — rust/tim2-core/src/res/audio_bank.rs (`read_score`, `ScoreTrack`) — Functions: `read_score`, `score_cases`, `find_score_device`, `read_track_list`, `insert_track`, `copy_tracks`
- [-] `src/seq.asm` — Replaced by real Red Book CD audio music streaming from `game/cd/tim2.bin` via Web Audio (`web/main.ts`) — Functions: `_music_command`, `_dispatch_command`, `_detect_music`, `_init_music`, `_shutdown_music`, `_suspend_music`, `_music_option`, `_seek_sequence`, `_set_master_volume`, `_set_reverb`, `_queue_sequence`, `_stop_sequence`, `_pause_sequence`, `_fade_sequence`, `_set_loop`, `_mute_channels`, `_set_sequence_volume`, `_set_priority`, `_sequence_signal`, `_take_signal`, `_sequence_cue`, `_sequence_time`, `_send_note_off`, `_send_note_on`, `_send_controller`, `_send_program`, `_send_pitch`, `_unlink_sequence`, `_assign_channels`, `_advance_fade`, `_update_volume`, `_flush_volumes`, `_music_tick`, `_check_sample`, `_update_sample`, `_advance_sequence`, `_note_off`, `_note_on`, `_poly_pressure`, `_control_change`, `_program_change`, `_channel_pressure`, `_pitch_bend`, `_system_message`, `_cue_event`, `_skip_message`, `_scale_volume`, `_sequence_index`, `_prepare_tracks`, `_music_cue`, `_music_priority`, `_music_time`, `_music_seek`, `_music_volume`, `_music_pause`, `_music_detect`, `_music_init`, `_music_queue`, `_music_fade`, `_music_config`, `_music_level`, `_music_pitch`, `_music_stop`, `_music_loop`, `_music_signal`, `_music_reverb`, `_music_control`, `_music_shutdown`, `_music_mute`
- [x] `src/sndblock.c` — rust/tim2-core/src/res/audio_bank.rs (`read_sound_entry`) — Functions: `read_sound_block`
- [x] `src/sndentry.c` — rust/tim2-core/src/res/audio_bank.rs (`read_sound_entry`, `SoundBankEntry`) — Functions: `read_sound_entry`
- [x] `src/sound.c` — rust/tim2-core/src/res/sound.rs (`parse_sx_index`, `load_raw_sfx`) — Functions: `open_sound`, `stop_sound`, `select_bank`, `load_sound`, `release_sound`
- [x] `src/stream.c` — rust/tim2-core/src/res/audio_bank.rs (`parse_voc_stream`, `VocStream`) — Functions: `start_stream`, `close_stream`, `reset_stream`, `stream_load`, `load_stream_file`, `stream_play`, `stream_active`, `stream_position`, `stream_range`, `stream_tick`

## 9. DOS-Specific / Platform-Replaced Modules (`[-]`)
*Files: 79 — `[x]` 0 | `[~]` 0 | `[ ]` 0 | `[-]` 79*

- [-] `src/audioapi.asm` — DOS digital audio driver ASM API — replaced by Web Audio API — Functions: `_pump_stream
_pump_stream label far`, `_sample_position
_sample_position label far
    mov ax`, `13
    push bp
    mov bp`, `sp
    push di
    push si
    sub sp`, `6
    mov si`, `sp
    call dword ptr _audio_driver`
- [-] `src/bmpcache.c` — EMS bitmap cache — replaced by `AssetCache.bitmaps` — Functions: `load_bitmap`, `free_bitmap`, `ensure_bitmap`, `evict_bitmap`, `get_bitmap`, `bitmap_count`
- [-] `src/bmpexp.c` — Planar EMS frame expansion — decoded directly to linear indexed pixels — Functions: `expand_ems`, `expand_frames`
- [-] `src/bmpstate.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/bounds.c` — Line/rope dirty-rect subdivision — full redraw per frame — Functions: `mark_screen`, `mark_line`, `mark_rope_span`, `mark_area`, `redraw_rect`
- [-] `src/chdir.c` — DOS chdir — browser/virtual archive — Functions: `change_directory`
- [-] `src/chstate.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/crtc.asm` — VGA CRTC split-screen register programming — replaced by Bevy 2D texture — Functions: `_set_split_line`, `_set_display_end`
- [-] `src/dac.asm` — DOS DAC driver defaults — replaced by Web Audio API — Functions: `_bind_audio`, `_audio_interrupt`, `_audio_command`
- [-] `src/damage.c` — Dirty-region part damage scan — full redraw per frame — Functions: `flag_damaged_parts`, `check_rope`, `mark_overlaps`
- [-] `src/dlgdata.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/drive.c` — DOS drive/MSCDEX detection — not applicable on Web — Functions: `drive_type`
- [-] `src/drivers.c` — DOS sound/music driver loader (`.DRV`) — replaced by Web Audio API — Functions: `load_drivers`
- [-] `src/drvchunk.c` — DOS driver bank chunk loader — replaced by `res/sound.rs` — Functions: `load_driver_chunk`
- [-] `src/drvend.c` — DOS driver shutdown — not applicable on Web — Functions: `stop_drivers`
- [-] `src/drvfree.c` — DOS driver tick/wait — replaced by Web Audio — Functions: `release_drivers`, `wait_driver`, `driver_tick`
- [-] `src/drvfx.c` — DOS linked voice SFX mixer — replaced by Web Audio `AudioBufferSourceNode` — Functions: `start_linked_voice`, `linked_voice`, `stop_effect`, `free_voices`, `start_effect`, `stop_effects`
- [-] `src/drvlevel.c` — DOS driver volume/position — replaced by Web Audio `GainNode` — Functions: `driver_volume`, `driver_position`, `driver_level`
- [-] `src/drvload.c` — DOS SSM driver bank loader — replaced by Web Audio — Functions: `driver_load`
- [-] `src/drvplay.c` — DOS driver play dispatch — replaced by `web/main.ts` — Functions: `find_sound_entry`, `driver_play`
- [-] `src/drvstart.c` — DOS driver init — replaced by `ensureAudio()` — Functions: `start_drivers`
- [-] `src/drvstop.c` — DOS driver stop — replaced by `__tim2StopAllSfx` — Functions: `driver_stop`
- [-] `src/edstate.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/ems.c` — EMS heap manager — replaced by Rust heap — Functions: `open_local_heap`, `close_local_heap`, `allocate_local`, `free_local`, `enter_local_heap`, `leave_local_heap`
- [-] `src/emsdrv.asm` — EMS INT 67h driver — not applicable on Web — Functions: `_map_ems`, `_create_ems`, `_release_memory`, `_allocate_ems`, `_free_ems`, `_map_ems_pages`, `_map_ems_offset`, `_map_ems_upper`, `_prepare_ems`, `_release_default_ems`, `_restore_ems`
- [-] `src/emsheap.asm` — EMS 16K page allocator — not applicable on Web — Functions: `_heap_set_break`, `_heap_grow`, `_heap_free`, `_heap_trim`, `_heap_merge`, `_heap_unlink`, `_heap_insert`, `_heap_alloc`, `_heap_first`, `_heap_append`, `_heap_split`
- [-] `src/estate.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/filelist.c` — DOS directory search — replaced by `localStorage` custom level library + `RESOURCE.MAP` — Functions: `list_files`, `free_file_list`
- [-] `src/fstate.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/gamevars.c` — DOS support/data module
- [-] `src/getdir.c` — DOS cwd query — not applicable on Web — Functions: `get_directory`
- [-] `src/gfxdata.asm` — Static DOS global state / data segment table (replaced by Rust structs/consts) — Functions: `_text_color`, `_text_background`, `_text_mode`, `_port_enabled
public _port_left`, `_port_right`, `_port_top`, `_port_bottom
public _fill_style`, `_fill_color`, `_pen_color`, `_color_mask
public _third_page`, `_game_page`, `_page_base`
- [-] `src/inputdat.asm` — Static DOS global state / data segment table (replaced by Rust structs/consts) — Functions: `_timer_ready`, `_cursor_ticks`, `_keyboard_ready`, `_mouse_ready
input_start label byte
zero_to macro address`
- [-] `src/layers.c` — Widget dirty-region redraw — full redraw per frame — Functions: `release_cleared_regions`, `draw_group`, `draw_layer`, `refresh_cleared_regions`
- [-] `src/links.c` — Dirty-region scheduling — full redraw per frame — Functions: `mark_connections`, `mark_belt`, `mark_rope`, `mark_part_bounds`, `mark_part`, `clear_dirty_regions`
- [-] `src/mcursor.c` — Hardware/planar cursor painter — replaced by `Framebuffer::blit_bitmap` — Functions: `paint_cursor`, `cursor_port`, `button_event`
- [-] `src/memory.c` — DOS conventional memory allocator — replaced by Rust heap/WASM linear memory — Functions: `init_memory`, `allocate`, `deallocate`, `offer_setup`
- [-] `src/mkeys.c` — DOS mouse/key latch polling — replaced by Bevy input events — Functions: `read_input`, `get_position`, `mouse_position`, `clear_buttons`, `set_mouse_flags`, `select_cursor`, `mouse_speed`, `mouse_callback`, `poll_buttons`
- [-] `src/mouse.c` — DOS mouse driver setup — replaced by Bevy `CursorMoved`/`MouseButtonInput` — Functions: `init_mouse`, `close_mouse`, `load_cursors`, `cursor_mode`, `show_cursor`, `hide_cursor`, `mouse_palette`
- [-] `src/mstate.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/mupdate.c` — VGA cursor background save/restore — full software cursor drawn last per frame — Functions: `mouse_update`, `mouse_rect`
- [-] `src/ovstate.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/patch.c` — MT-32/MIDI patch bank loader — DOS driver specific — Functions: `load_patch`
- [-] `src/planar.asm` — VGA Mode X planar bit operations — replaced by linear 8-bit `Framebuffer` — Functions: `_decode_planar`
- [-] `src/redraw.c` — VGA page flipping / dirty widget repaint — replaced by Bevy GPU texture upload — Functions: `paint_clipped`, `refresh_mouse`, `reset_pages`, `use_clip`, `use_full_clip`, `reset_clip`, `repaint_widgets`, `paint_field`, `present_frame`, `draw_field`, `update_mouse_bounds`
- [-] `src/regions.c` — Dirty-rectangle allocator — full 640x480 software blit runs effortlessly at 60fps — Functions: `init_regions`, `close_regions`, `recycle_regions`
- [-] `src/release.c` — DOS driver release helper — not applicable on Web — Functions: `driver_release`
- [-] `src/remove.c` — DOS file delete — replaced by `localStorage` deletion — Functions: `remove_file`
- [-] `src/rename.c` — DOS file rename — not applicable on Web — Functions: `rename_file`
- [-] `src/resdata.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/resize.asm` — DOS memory block resize — not applicable on Web — Functions: `_resize_block`
- [-] `src/resmgr.c` — DOS handle-based resource eviction cache — replaced by `AssetCache` HashMaps — Functions: `init_resources`, `close_resource_table`, `add_resource`, `remove_resource`, `find_resource`, `lock_resource`, `unlock_resource`, `resource_name`, `resource_data`, `resource_index`, `resource_ref_count`, `set_resource_data`, `set_resource_index`, `resource_refs`, `release_resource`, `reclaim_memory`, `resource_entry`
- [-] `src/runstate.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/sndmem.c` — DOS DMA sound memory pool — replaced by Web Audio `AudioBuffer` cache — Functions: `init_sound_pools`, `close_sound_pools`, `alloc_sound`, `free_sound`
- [-] `src/split.c` — VGA split-screen layout — replaced by unified 640x480 framebuffer — Functions: `split_screen`
- [-] `src/splitvga.c` — Restore split-screen after intro — not needed on Web — Functions: `ensure_split_screen`
- [-] `src/stredit.c` — Far-pointer text buffer edits — replaced by Rust `String` — Functions: `far_number`, `insert_char`, `delete_char`, `replace_char`, `next_word`, `previous_word`
- [-] `src/strings.c` — 16-bit far-pointer string helpers — replaced by Rust `str`/`String` — Functions: `far_length`, `far_copy`, `far_copy_n`, `far_append`, `far_nicmp`, `far_icmp`, `far_ncmp`, `far_cmp`, `far_find`, `far_ifind`, `far_rfind`
- [-] `src/tipdata.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/tstate.c` — Static DOS global state / data segment table (replaced by Rust structs/consts)
- [-] `src/vgapixel.asm` — VGA DAC RGB palette registers — replaced by `Palette` + `write_rgba` — Functions: `_read_dac`, `_write_dac`, `_pixels_to_planes`, `_planes_to_pixels`
- [-] `src/video/boxes.asm` — DOS ASM box fill — replaced by `Framebuffer::fill_box` — Functions: `_fill_box`
- [-] `src/video/farmem.asm` — 16-bit far memory copy — replaced by Rust slices — Functions: `move_far
public copy_far_bytes
public _far_fill
public normalize_pointer`
- [-] `src/video/framebuf.asm` — DOS planar framebuffer alloc — replaced by `Vec<u8>` — Functions: `_set_frame_flag`
- [-] `src/video/joyport.asm` — DOS gameport joystick — not applicable on Web — Functions: `_video_line`
- [-] `src/video/keyirq.asm` — INT 09h/1Ch keyboard ISR — replaced by Bevy/DOM keyboard events — Functions: `_copy_box
public _start_keyboard
public reset_keyboard
public _keyboard_probe
public _read_key
public _key_pressed`
- [-] `src/video/mouseirq.asm` — INT 33h mouse ISR — replaced by Bevy/DOM pointer events — Functions: `_start_mouse
public _install_mouse
public reset_mouse
public _poll_mouse
public _move_mouse
public _mouse_button`
- [-] `src/video/packdraw.asm` — DOS packed bitmap run blitter — replaced by `Framebuffer::blit_bitmap` — Functions: `_draw_packed
public _draw_packed_runs`
- [-] `src/video/palette.asm` — VGA DAC register writes — replaced by `Palette` — Functions: `_draw_planar
public _draw_scaled
public _setup_vga
public _video_noop
public _load_palette
public _set_palette
public _free_palette`
- [-] `src/video/pixmem.asm` — DOS pixel buffer alloc — replaced by `Vec<u8>` — Functions: `_capture_box
public _pixel_bytes
public _alloc_pixels
public _free_pixels`
- [-] `src/video/spans.asm` — DOS span conversion — replaced by `Framebuffer` — Functions: `_draw_polygon`
- [-] `src/video/tickirq.asm` — INT 08h PIT timer ISR — replaced by Bevy `Time` fixed-step accumulator — Functions: `_install_tick
public _remove_tick
public _start_timer
public _stop_timer`
- [-] `src/video/tilepack.asm` — DOS packed tile scaler — replaced by `Framebuffer::draw_backdrop` — Functions: `_tile_packed`
- [-] `src/video/tileplan.asm` — VGA planar tile blitter — replaced by `Framebuffer` — Functions: `screen_plane
public screen_chunky
public clip_tile
public _tile_planar`
- [-] `src/video/vgaclip.asm` — VGA hardware viewport clip — replaced by `Framebuffer::set_clip` — Functions: `check_video_rom
public clip_edges`
- [-] `src/video/vidload.asm` — Video driver overlay loader — replaced by Bevy/WebGL2 — Functions: `load_video_overlay`
- [-] `src/video/vidmode.asm` — VGA Mode 13h/X setup — replaced by HTML `<canvas>` — Functions: `_install_divide_handler
public _get_pixel
public _put_pixel
public _restore_box
public _open_video
public _stop_video
public _restore_video`
- [-] `src/voice.c` — DOS driver voice header helper — replaced by Web Audio — Functions: `skip_sound_header`, `make_voice`, `stop_linked_voice`
- [-] `src/voices.c` — DOS 7-voice allocator — replaced by `SFX_MAX_VOICES` pool in `web/main.ts` — Functions: `find_voice`, `allocate_voices`, `find_playing`, `playing_voice`
