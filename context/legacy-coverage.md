---
title: The tests that cover each kept legacy row
topic: reference
sources:
  - context/legacy.md (the audit and treemom's decisions)
  - context/decisions/2026-12-09-legacy-fates.md (row to definition-of-done item)
  - SPECS.md sections 3, 15.4 and 15.6 (package 34)
  - cargo test --workspace --locked -- --list, run 2026-12-11 (2,212 tests)
updated: 2026-12-11
status: stable
---

# The tests that cover each kept legacy row

## Summary

`SPECS.md` 15.4 (P16) says a legacy row decided keep or change must be covered by a test before the old code behind it is removed. This note is that list, made by package 34 before it deleted the old `src/`, `balance/`, `docs/superpowers/` and `.claude/GUIDELINES.md`. Every row decided keep or change is listed with its definition-of-done item, what the new spec keeps of it, and the tests that exercise it. Each test is named by its file and function, and each was checked against the test list and read. No row that the old code implemented as behaviour is without a test. Where a cloud test cannot see something (how it looks and feels on screen, two real machines, real graphics drivers, release-build speed), the note says so, and the final review (`deliverables/final-review.md`, package 35) covers that part.

## Details

How to read an entry: **Keeps** is what the row becomes in `SPECS.md`, in one line. **Tests** are `file` `function`; run one with `cargo test --workspace --locked <function>`. **Partial** says what the tests cannot check and where it is checked instead.

Rows decided drop have nothing to cover: L43, L46, L48, the `.claude/GUIDELINES.md` part of L49, L50, L51, L52, L53, L54, L56, L57, L58, L59, L61, L62, L63 (`SPECS.md` A62, A77 and 15.3).

### Game features

**L1, match flow** (change; UN4)
Keeps: the phases lobby, draft/ban, build, battle, round result, game over, as the explicit state machine of section 4 with a timer and allowed actions per state.
Tests:
- `crates/session/tests/match_flow.rs` `section_4_1_every_state_is_entered_in_order`
- `crates/session/tests/match_flow.rs` `section_4_2_the_build_timer_runs_down_and_locks_in_when_it_ends`
- `crates/session/tests/match_flow.rs` `section_4_2_the_result_screen_ends_after_4_s_or_on_continue`
- `crates/session/tests/match_flow.rs` `section_4_2_the_ban_timer_confirms_the_current_picks_when_it_ends`
- `crates/ui/tests/interface.rs` `section_4_1_each_state_of_the_match_has_its_screen`

**L2, the 13 unit kinds** (keep; UN1)
Keeps: the 13 kinds with their stats, as the data table of section 12.1.
Tests:
- `crates/sim/src/data/units.rs` `every_row_matches_section_12_1`
- `crates/sim/src/data/units.rs` `projectile_is_none_exactly_when_speed_is_zero_for_the_five_melee_kinds`
- `crates/sim/tests/scenarios.rs` `section_13_8_each_kind_meets_at_least_three_others`
- `crates/harness/tests/scenario_command.rs` `every_golden_scenario_prints_its_committed_digests`
Partial: "each can be bought and fielded" on screen is the final review.

**L3, packs and tiers** (keep; UN5)
Keeps: units come only as packs; 13 packs with the baseline's sizes, costs and tiers (section 12.2).
Tests:
- `crates/sim/src/data/packs.rs` `every_row_matches_section_12_2_in_table_order`
- `crates/sim/src/data/packs.rs` `derived_columns_follow_their_formulas`
- `crates/sim/src/data/packs.rs` `there_is_one_pack_per_kind_and_pack_finds_it`
- `crates/session/src/draft/plan/tests.rs` `r8_25_buying_appends_the_pack_with_the_next_free_counter_as_its_id`

**L4, special unit behaviours** (keep; UN2)
Keeps: Berserker rage, the Shield's barrier, the Interceptor shooting down rockets, minimum range with retreat, splash (sections 8.4 to 8.6).
Tests:
- `crates/sim/src/attack/rate.rs` `example_3_berserker_rage_rises_in_a_straight_line_to_two_and_a_half_times`
- `crates/sim/src/projectile/flight.rs` `r8_9_a_barrier_absorbs_a_projectile_whose_segment_touches_its_disc`
- `crates/sim/src/attack/interception.rs` `r8_7_an_interceptor_shoots_down_an_enemy_rocket_in_range`
- `crates/sim/src/movement/walk.rs` `r8_4_a_unit_with_a_minimum_range_steps_away_from_a_target_that_is_too_near`
- `crates/sim/src/projectile/flight.rs` `example_10_a_shell_that_hits_a_chaff_kills_it_and_the_five_within_45`
Also: `crates/sim/src/attack/attacks.rs` `r8_11_melee_splash_hits_the_attackers_other_enemies_around_the_target`.
Partial: "play a battle with every kind" on screen is the final review.

**L5, techs** (keep; UN6)
Keeps: the 31 techs, stat and behavioural, bought per kind at 200 plus 200 per tech already owned for that kind (section 12.3, R8.22).
Tests:
- `crates/sim/src/data/techs.rs` `every_row_has_the_type_kinds_and_stat_changes_of_section_12_3`
- `crates/sim/src/state/stats.rs` `r8_1_each_stat_tech_does_what_its_row_says`
- `crates/sim/src/rules/economy.rs` `example_14_tech_prices`
- `crates/sim/tests/scenarios.rs` `section_13_8_every_tech_is_owned_by_a_player_with_units_of_its_kind`
- `crates/sim/tests/whole_battles.rs` `the_tech_scenarios_set_the_behaviour_techs_off`
Behavioural techs one by one, for example: `crates/sim/src/attack/rate.rs` `example_4_entrench_adds_three_twenty_fifths_per_stack_with_the_tech`; `crates/sim/src/movement/targeting.rs` `r8_3_taunt_forces_the_target_whatever_else_is_near_or_kept`; `crates/sim/src/attack/attacks.rs` `charge_doubles_the_first_attack_made_100_or_more_from_the_start`; `crates/sim/src/projectile/kill_effects.rs` `r8_10_scavenge_makes_new_chaff_for_the_killers_owner_at_the_victims_position`; `crates/sim/src/attack/interception.rs` `r8_7_flak_burst_damages_the_interceptors_enemies_inside_the_rockets_splash`; `crates/sim/src/projectile/flight.rs` `r8_9_reflective_barrier_returns_3_20_of_the_damage_ignoring_armour`. The decided changes: `crates/sim/src/data/techs.rs` `armour_applies_to_twelve_kinds_and_evasion_changes_no_stat` (Chaff has no armour tech) and `crates/sim/src/projectile/flight.rs` `r8_9_a_sentinel_with_the_barrier_tech_has_a_barrier_of_radius_40`.

**L6, economy and scoring** (keep; UN7)
Keeps: 3,000 LP, 200 x round gold plus what was kept, 3 packs a round, the loser pays the unit values of the winner's survivors, the 90 s time limit with timeout damage; a draw when both reach 0.
Tests:
- `crates/sim/src/rules/match_state.rs` `r8_20_a_duel_starts_with_two_players_at_3000_lp_and_no_gold`
- `crates/sim/src/rules/economy.rs` `r8_20_gold_is_added_to_what_the_player_kept`
- `crates/sim/src/rules/plan.rs` `r8_22_step_1_a_fourth_pack_is_refused`
- `crates/sim/tests/whole_battles.rs` `example_15_the_loser_pays_the_unit_values_of_the_winners_survivors`
- `crates/sim/tests/whole_battles.rs` `example_16_when_time_runs_out_each_player_pays_the_living_enemies`
Also: `crates/sim/src/state/tick.rs` `r8_15_the_battle_is_over_at_tick_2700_whoever_is_alive`, `r8_15_a_projectile_in_flight_keeps_the_battle_going`; `crates/sim/src/rules/result.rs` `example_17_both_players_out`.

**L7, build phase** (keep; UN8)
Keeps: within the timer, buy packs that drop into the deploy zone, move, multi-select, rotate, sell, undo every edit, grid toggle; earlier rounds' packs locked; overlap and zone checks.
Tests:
- `crates/session/src/draft/plan/tests.rs` `r8_25_a_bought_pack_drops_at_the_centre_of_the_deploy_zone`
- `crates/session/src/draft/plan/tests.rs` `r8_25_undo_reverts_the_most_recent_step_first`
- `crates/session/src/draft/plan/tests.rs` `r8_25_selling_refunds_the_full_cost`
- `crates/ui/src/screens/build/tests.rs` `r8_27_earlier_packs_are_locked`
- `crates/sim/src/rules/plan.rs` `r8_22_step_3_a_pack_over_a_pack_from_an_earlier_round_is_refused`
Also: `crates/ui/src/screens/build/tests.rs` `un16_a_drag_box_selects_own_packs_of_this_round`, `section_10_5_rotate_sell_and_undo_by_key`, `section_10_5_the_grid_toggle_lasts_and_shows_on_the_button`; `crates/sim/src/rules/plan.rs` `r8_24_a_box_past_any_edge_of_the_deploy_zone_is_refused`.
Partial: dragging with a real mouse is the final review.

**L8, battle simulation** (change; UN9)
Keeps: the same rules (canonical order by ID, nearest target with line of sight preferred, ties to the lower ID, move, attack, projectiles), rebuilt as a headless fixed-step simulation.
Tests:
- `crates/sim/src/movement/targeting.rs` `r8_3_a_unit_without_a_target_takes_the_nearest_enemy_in_search_range`
- `crates/sim/src/movement/targeting.rs` `r8_3_a_candidate_in_line_of_sight_is_preferred_to_a_nearer_one_behind_a_wall`
- `crates/sim/src/movement/targeting.rs` `r6_5_of_two_equally_near_enemies_the_lower_id_wins`
- `crates/sim/src/attack/attacks.rs` `r8_11_attackers_act_in_id_order`
- `crates/sim/tests/ground_rules.rs` `r6_2_sim_has_no_hidden_inputs`
Also: `crates/sim/src/movement/walk.rs` `section_6_6_targets_are_chosen_before_the_move_of_the_same_tick`.

**L9, draft/ban** (keep; UN10)
Keeps: a host option; each player bans up to 2 kinds before round 1; banned kinds leave the shop for both.
Tests:
- `crates/sim/src/rules/bans.rs` `r8_29_a_player_may_pick_no_kind_one_kind_or_two_different_kinds`
- `crates/sim/src/rules/bans.rs` `r8_29_the_banned_set_is_the_union_of_all_players_picks`
- `crates/session/tests/match_flow.rs` `r8_29_the_ban_phase_picks_commits_reveals_and_bans`
- `crates/session/src/draft/plan/tests.rs` `r8_29_a_banned_kind_cannot_be_bought`
- `crates/ui/src/screens/build/tests.rs` `section_10_5_the_shop_offers_the_packs_not_banned_by_tier`

**L10, terrain walls** (change; UN11)
Keeps: walls as a host option (off, random, or one of five layouts for the whole match) that block movement, line of sight and projectiles; no pack on a wall; cover is later.
Tests:
- `crates/sim/src/field/sight.rs` `r8_13_a_wall_grown_by_3_blocks_line_of_sight`
- `crates/sim/src/attack/attacks.rs` `r8_11_a_unit_that_cannot_see_its_target_keeps_its_cooldown_melee_included`
- `crates/sim/src/projectile/flight.rs` `r8_8_a_wall_removes_a_projectile_and_nothing_is_damaged`
- `crates/sim/src/movement/walk.rs` `r8_4_a_push_into_the_blocked_cells_stops_at_their_edge`
- `crates/sim/src/rules/plan.rs` `r8_22_step_3_a_pack_on_or_too_close_to_a_wall_is_refused`
Also: `crates/sim/src/attack/interception.rs` `r8_7_a_rocket_behind_a_wall_is_not_shot_down`; `crates/sim/src/data/layouts.rs` `wall_layouts_match_section_12_5`; `crates/protocol/tests/hash.rs` `r7_10_walls_in_use_for_each_setting`; `crates/sim/tests/scenarios.rs` `no_scenario_puts_a_unit_in_a_blocked_cell_or_outside_the_arena`.
Partial: "play each layout" on screen is the final review.

**L11, arena for more players** (change, later; TC4, NE6)
Keeps: the two-player board ships; the networking, protocol, lobby and simulation already take 8 players.
Tests:
- `crates/sim/tests/determinism.rs` `a_battle_of_eight_teams_on_test_8_runs_to_the_end`
- `crates/session/src/online/traffic/tests.rs` `section_7_12_eight_clients_join_test_8_play_two_rounds_and_verify_every_round`
- `crates/session/src/match_flow/flow/tests.rs` `section_7_12_a_lobby_on_test_8_seats_seven_joiners`
- `crates/ai/tests/plans.rs` `r8_22_every_plan_of_eight_ais_in_test_8_is_valid_and_repeatable`

**L12, the AI opponent** (keep; UN12)
Keeps: play alone from the main menu against the random or the counter-picking builder, which plays by a player's rules.
Tests:
- `crates/ai/tests/packs.rs` `r8_33_random_at_most_3_packs_however_much_gold_is_left`
- `crates/ai/tests/packs.rs` `r8_33_counter_picking_adjusts_the_shares_after_a_round_another_team_won`
- `crates/ai/tests/plans.rs` `r8_22_every_plan_of_a_duel_with_each_wall_layout_is_valid`
- `crates/session/tests/match_flow.rs` `section_4_3_play_against_the_ai_opens_the_lobby_with_the_ai_in_the_second_seat`
- `crates/game/src/core/tests.rs` `a_whole_match_against_the_ai_from_the_main_menu_to_game_over_and_back`
Also: `crates/ai/tests/techs.rs` `r8_32_the_budget_is_a_third_of_the_gold_rounded_down`.

**L13, chat** (keep; NE7)
Keeps: text chat to the players of the match only, at most 200 characters, never logged, with mute and the four shortcuts.
Tests:
- `crates/session/tests/online.rs` `r7_15_chat_works_in_the_lobby_and_in_every_match_state`
- `crates/session/tests/online.rs` `r7_15_the_four_shortcuts_typed_alone_are_sent_as_their_texts`
- `crates/session/tests/online.rs` `r7_15_a_muted_players_messages_are_dropped_on_the_muting_client_only`
- `crates/session/tests/online.rs` `r7_15_chat_text_and_names_are_never_written_to_events_or_the_match_file`
- `crates/protocol/tests/messages.rs` `r7_3_chat_over_200_characters_is_refused`
Also: `crates/ui/src/base/pieces/tests.rs` `section_10_11_enter_sends_and_closes`.

**L14, surrender and rematch** (keep; UN13)
Keeps: surrender from the escape menu ends the match for both; rematch from game over keeps seats, colours and settings.
Tests:
- `crates/session/tests/match_flow.rs` `section_4_1_a_surrender_in_build_ends_the_match_for_the_other_player`
- `crates/session/tests/online.rs` `r7_21_a_surrender_takes_effect_when_it_comes_back_from_the_host`
- `crates/session/tests/match_flow.rs` `r7_16_a_rematch_returns_to_the_lobby_with_the_same_seats_colours_and_settings`
- `crates/session/tests/online.rs` `r7_16_a_rematch_returns_both_clients_to_the_lobby_and_a_new_start_a_new_match_id`
- `crates/ui/src/screens/escape_menu/tests.rs` `section_10_10_surrender_after_confirming`

**L15, team colours** (keep; UN14)
Keeps: a colour picked in the lobby from a colour-blind-friendly palette, plus a pattern per team so teams never differ by colour alone.
Tests:
- `crates/render/tests/tables.rs` `section_12_6_every_row_of_the_team_table`
- `crates/render/tests/tables.rs` `section_12_6_no_two_entries_share_a_colour_or_a_pattern`
- `crates/render/tests/shapes.rs` `section_12_6_the_eight_patterns_are_told_apart_however_they_are_turned`
- `crates/render/src/world/tests/battle.rs` `section_12_6_the_pattern_turns_with_the_unit_and_stays_off_the_rim`
- `crates/ui/src/screens/lobby/tests.rs` `section_10_3_picking_a_team_entry`
Partial: no test simulates colour-vision deficiencies; the tests check the palette table of section 12.6, the patterns and contrast. The palette check under simulated deficiencies is a look at the screen in the final review.

**L16, combat statistics** (keep; UN15)
Keeps: damage dealt, damage soaked and kills per unit and per pack, per round and in total, shown in the pack panel.
Tests:
- `crates/sim/src/attack/damage.rs` `r8_12_the_hp_removed_is_added_to_both_units_statistics`
- `crates/sim/src/rules/result.rs` `un15_unit_statistics_are_added_to_the_packs_round_and_match_totals`
- `crates/sim/src/rules/result.rs` `un15_spawned_units_count_towards_the_pack_of_the_chaff_that_spawned_them`
- `crates/ui/src/screens/build/tests.rs` `un15_the_panel_of_an_own_pack`

### Screens and interface

These are tested with the interface library's test harness, which lays out each screen and drives it by key and click without a window. How the screens look and feel is the final review's.

**L17, main menu and lobby** (change; UI1)
Keeps: Host match, Join match, Play against the AI, Settings, Quit and the display name on the main menu; hosting opens the lobby with the invite; joining is one field; one lobby for every way of playing, with the host's match settings, team pick and Ready.
Tests:
- `crates/ui/src/screens/main_menu/tests.rs` `section_10_2_the_menu`
- `crates/ui/src/screens/main_menu/tests.rs` `section_7_3_host_match_is_one_action`
- `crates/ui/src/screens/main_menu/tests.rs` `section_10_2_a_copied_invite_fills_the_field`
- `crates/ui/src/screens/lobby/tests.rs` `section_10_3_terrain_walls_steps_through_its_values`
- `crates/session/tests/online.rs` `section_7_3_hosting_opens_the_lobby_with_the_host_in_seat_0_and_shows_the_invite`
Also: `crates/ui/src/screens/lobby/tests.rs` `section_10_3_ready`, `section_10_3_start_match`.

**L18, draft/ban screen** (change; UI2)
Keeps: a grid of the 13 kinds, pick up to 2, confirm.
Tests:
- `crates/ui/src/screens/draft_ban/tests.rs` `section_10_4_thirteen_cards_in_order_as_one_stop`
- `crates/ui/src/screens/draft_ban/tests.rs` `section_10_4_space_or_enter_toggles_a_ban`
- `crates/ui/src/screens/draft_ban/tests.rs` `section_10_4_a_third_pick_is_refused`
- `crates/ui/src/screens/draft_ban/tests.rs` `section_10_4_confirm_bans`

**L19, build screen** (change; UI3)
Keeps: shop, gold, timer, army value, both players' LP, placement overlays; movable packs outlined and tinted; an invalid place shown by colour and a cross.
Tests:
- `crates/ui/src/screens/build/tests.rs` `section_10_5_the_top_bar`
- `crates/ui/src/screens/build/tests.rs` `section_10_5_enter_on_a_shop_item_buys_the_pack_at_once`
- `crates/render/src/world/tests/planning.rs` `section_10_5_a_movable_pack_has_an_outline_and_a_ground_tint`
- `crates/render/src/world/tests/planning.rs` `section_10_5_dragged_packs_are_drawn_at_their_place_plus_the_offset` (an invalid place is drawn in the warning colour with a cross)
- `crates/ui/src/screens/build/tests.rs` `section_10_5_a_drag_onto_another_pack_is_not_applied`
- `crates/ui/src/screens/build/tests.rs` `r11_8_the_screen_passes_the_checks`

**L20, tech panel** (change; UI4)
Keeps: the panel of the selected pack with its stats, its techs and its combat statistics.
Tests:
- `crates/ui/src/screens/build/tests.rs` `un15_the_panel_of_an_own_pack`
- `crates/ui/src/screens/build/tests.rs` `section_10_5_a_tech_card_that_cannot_be_bought`
- `crates/ui/src/screens/build/tests.rs` `section_10_5_the_panel_of_another_players_pack`
- `crates/session/src/draft/plan/tests.rs` `r8_25_undo_reverts_a_tech_purchase`

**L21, battle screen and HUD** (change; UI5)
Keeps: units with health bars, barriers, projectiles, splash, the round timer and LP.
Tests:
- `crates/render/src/world/tests/battle.rs` `section_12_9_the_health_bar_is_2r_wide_r_4_high_and_r_2_above`
- `crates/render/src/world/tests/battle.rs` `section_10_6_a_barrier_is_a_ring_with_an_arc_for_its_hp`
- `crates/render/src/world/tests/battle.rs` `section_12_9_a_splash_ring_is_drawn_for_300_ms`
- `crates/ui/src/screens/battle/tests.rs` `section_10_6_the_battle_clock_counts_down_from_1_30`
- `crates/ui/src/screens/battle/tests.rs` `section_10_6_the_bars_and_the_arena_view`
Partial: real drawing on a graphics card is the final review ("watch a battle").

**L22, round result and game over** (change; UI6)
Keeps: winner and LP damage; game over with the winner and statistics; plain words when a round did not count; the agreement itself shown only with the debug tools.
Tests:
- `crates/ui/src/screens/round_result/tests.rs` `section_10_7_a_verified_round`
- `crates/ui/src/screens/round_result/tests.rs` `r7_12_not_verified`
- `crates/ui/src/screens/round_result/tests.rs` `q203_status_sentences`
- `crates/ui/src/screens/game_over/tests.rs` `section_10_8_the_headline`
- `crates/ui/src/screens/game_over/tests.rs` `section_10_8_the_rounds_that_did_not_count`

**L23, escape menu** (change; UI7)
Keeps: resume, settings, surrender; pauses only against the AI; blocks other input while open.
Tests:
- `crates/ui/src/screens/escape_menu/tests.rs` `section_10_10_resume_and_settings`
- `crates/ui/src/base/router/tests.rs` `section_10_10_the_menu_pauses_against_the_ai_and_in_a_replay`
- `crates/ui/src/base/router/tests.rs` `w6_the_screen_underneath_gets_no_input`
- `crates/game/src/input/tests.rs` `an_open_menu_swallows_every_action_but_toggle_fullscreen`
- `crates/game/src/core/tests.rs` `the_escape_menu_pauses_a_match_against_the_ai_and_blocks_the_camera`

**L24, settings** (change; ST3, ST4)
Keeps: grouped client settings with current values and reset to defaults, saved between runs; match settings stay with the host in the lobby.
Tests:
- `crates/settings/tests/file.rs` `settings_round_trip_through_the_file`
- `crates/settings/tests/file.rs` `saving_creates_the_folder_and_loading_reads_the_same_settings`
- `crates/ui/src/screens/settings/tests.rs` `section_10_9_the_pages_hold_their_settings`
- `crates/ui/src/screens/settings/tests.rs` `section_10_9_reset_this_page_stages_its_defaults`
- `crates/game/src/core/tests.rs` `apply_puts_the_settings_into_effect_and_writes_the_file`
Partial: quitting and relaunching the real game is the final review.

**L25, camera** (change; CA1, CA2)
Keeps: grab-the-ground pan, keyboard pan from the camera transform, rotation, zoom about the ground focus point (not the cursor), each player starting with their own half at the bottom.
Tests:
- `crates/camera/tests/drag.rs` `a_drag_keeps_the_grabbed_point_under_the_cursor_at_every_rotation`
- `crates/camera/tests/start_and_zoom.rs` `zoom_keeps_the_focus_point_fixed`
- `crates/camera/tests/pan.rs` `pan_directions_come_from_the_transform_at_every_rotation`
- `crates/camera/tests/projection.rs` `each_player_starts_with_their_own_half_at_the_bottom`
- `crates/camera/tests/frame_rate.rs` `a_zoom_notch_eases_the_same_at_30_and_144_frames_a_second`
Partial: the feel of the camera is the final review.

**L26, interface scale** (change; W10)
Keeps: a user interface scale (75 to 200%) and a layout that holds at every scale and display mode.
Tests:
- `crates/ui/src/base/scale/tests.rs` `section_10_13_the_scales_run_from_75_to_200_in_steps_of_1`
- `crates/ui/src/base/scale/tests.rs` `section_10_13_docked_panels_narrow_and_never_overlap`
- `crates/ui/src/base/scale/tests.rs` `the_scale_is_set_on_the_context_as_its_zoom_factor`
- `crates/ui/src/base/access/tests.rs` `section_10_13_a_control_out_of_view_or_too_small_is_found`
- `crates/settings/tests/values.rs` `the_interface_scale_is_75_to_200_and_keeps_any_whole_per_cent`
Partial: walking every screen at the smallest and largest scale in each display mode is the final review.

**L27, flat shapes per kind** (keep; UI8)
Keeps: each kind drawn as its own flat shape, no two the same shape turned.
Tests:
- `crates/render/tests/shapes.rs` `section_12_9_no_two_kinds_are_the_same_shape_turned`
- `crates/render/tests/tables.rs` `section_12_9_every_row_of_the_look_table`
- `crates/render/tests/tables.rs` `section_12_9_no_two_kinds_share_a_shape`
- `crates/render/tests/shapes.rs` `section_12_9_the_trapezoid`

### Systems

**L28, rendering and windowing stack** (change; S10)
Not a behaviour. Keeps: wgpu, winit and egui at the versions of section 2.2; the old stack banned.
Checks:
- `crates/harness/tests/workspace.rs` `section_2_4_the_old_stack_is_not_in_the_dependency_tree`
- `crates/harness/tests/workspace.rs` `section_2_2_every_outside_crate_is_pinned_to_its_exact_version`
- `crates/render/src/device.rs` `section_2_3_the_primary_backends_come_first_then_opengl`
Partial: drawing on real graphics drivers under X11, Wayland and Windows is the final review.

**L29, networking transport** (change; NE1)
Keeps: host and join over the internet with an invite code, through iroh, with no third-party signalling server the project depends on.
Tests:
- `crates/net/src/network.rs` `hosting_and_connecting_report_connected_with_a_direct_path_on_loopback`
- `crates/net/src/network.rs` `messages_arrive_whole_and_in_order_both_ways`
- `crates/protocol/tests/invite.rs` `r7_5_invite_without_relay_is_55_characters`
- `crates/game/src/core/tests/online.rs` `two_games_meet_in_the_lobby_and_the_joiner_leaves`
Partial: `crates/net/tests/network.rs` `a_joiner_reaches_a_host_through_the_public_services` and `crates/game/src/core/tests/online.rs` `real_network_two_games_meet_in_the_lobby_over_the_internet` need the internet and are marked ignored (run by hand with `--ignored`). Two machines on different networks is the final review.

**L30, network messages** (change; NE5)
Keeps: every message specified with its fields and a protocol version; a different version is refused with a clear message.
Tests:
- `crates/protocol/tests/messages.rs` `section_13_8_every_message_round_trips`
- `crates/protocol/tests/messages.rs` `r7_3_different_protocol_version_has_close_code_2`
- `crates/protocol/tests/messages.rs` `r7_4_sender_is_the_from_field`
- `crates/session/tests/online.rs` `section_7_3_the_host_refuses_another_protocol_version_and_closes_with_code_2`
- `crates/session/tests/online.rs` `section_7_3_a_joiner_shows_the_version_message_for_another_protocol_version`

**L31, netcode model** (change; NE3, HR3)
Keeps: every client simulates from the same inputs and verifies by digest; the old host-pushes-state recovery is replaced by a replay and, on a second mismatch, a match that cannot be completed, reported on every client.
Tests:
- `crates/session/tests/online.rs` `dv2_a_whole_match_is_verified_under_delay_and_loss`
- `crates/session/tests/online.rs` `section_7_5_a_round_is_verified_when_every_digest_agrees`
- `crates/session/tests/online.rs` `r7_12_a_corrupted_client_gives_a_replay_and_then_a_match_that_cannot_be_completed`
- `crates/session/tests/report_rerun.rs` `section_13_4_both_sides_of_a_corrupted_duel_report_the_same_first_bad_tick`
- `crates/session/tests/online.rs` `section_7_1_a_battle_sends_only_digests_and_keep_alives`
Partial: a real network between two machines is the final review.

**L32, state hashing** (change; HR2, HR9)
Keeps: a digest specified field by field (BLAKE3 of the canonical bytes), the same on every platform, covering everything that affects the outcome.
Tests:
- `crates/sim/src/state/digest.rs` `hr9_changing_any_field_changes_the_bytes`
- `crates/sim/src/state/digest.rs` `r6_26_a_units_bytes_are_its_fields_in_table_order`
- `crates/protocol/tests/hash.rs` `r6_27_state_digest_is_the_first_16_bytes`
- `crates/harness/tests/scenario_command.rs` `every_golden_scenario_prints_its_committed_digests`
Partial: "the same on Windows and Linux" is checked by CI, whose Windows and Ubuntu jobs both run the golden digests test against the one committed file (`SPECS.md` 13.9).

**L33, canonical player IDs** (keep; TC9)
Keeps: a slot per player fixed for the match; every message carries its sender's slot; state is looked up by slot, never by position.
Tests:
- `crates/sim/src/rules/match_state.rs` `r6_17_the_lookup_reads_the_slot_not_the_place_in_the_list`
- `crates/protocol/tests/messages.rs` `r7_4_from_is_255_in_hello_and_a_slot_0_to_7_elsewhere`
- `crates/sim/tests/determinism.rs` `a_battle_of_eight_teams_on_test_8_runs_to_the_end`
- `crates/sim/src/rules/result.rs` `r8_30_a_result_names_players_by_slot`

**L34, unit IDs** (change; TC10)
Keeps: the owner assigns unit IDs and they travel with the plan; slot in the top 8 bits, so IDs cannot collide at 8 players and thousands of units.
Tests:
- `crates/sim/src/num/ids.rs` `r6_19_a_unit_id_holds_the_slot_in_the_top_8_bits`
- `crates/sim/src/num/ids.rs` `r6_19_a_counter_never_reaches_the_slot_bits`
- `crates/sim/src/rules/plan.rs` `r8_22_step_2_a_counter_may_not_reuse_one_of_an_earlier_round`
- `crates/session/src/draft/plan/tests.rs` `r6_19_the_counters_of_a_sold_pack_are_not_given_out_again`
- `crates/sim/tests/scenarios.rs` `section_9_3_ffa_5000`

**L35, pathfinding** (change; HR4)
Keeps: one distance field per team instead of per-unit A*, with the walking rules of section 8.4.
Tests:
- `crates/sim/src/field/distance.rs` `r8_2_one_enemy_on_open_ground_gives_10_straight_and_14_diagonally`
- `crates/sim/src/field/distance.rs` `r8_2_the_way_round_the_centre_block`
- `crates/sim/src/field/distance.rs` `following_the_field_never_enters_a_blocked_cell_and_always_lowers_dist`
- `crates/sim/src/movement/walk.rs` `r8_4_a_unit_whose_straight_way_crosses_the_blocked_cells_follows_the_field`
- `crates/sim/tests/determinism.rs` `duel_2000_runs_the_same_twice`
Partial: the time budgets of section 9.3 are measured by `mech-bench` and the bench scene on the reference machine, not by a test (HR4 is checked by benchmark results and a review of the per-tick algorithms).

**L36, movement and collision** (change; HR4)
Keeps: the push-apart and wall rules, through a uniform grid instead of the all-pairs loop.
Tests:
- `crates/sim/src/movement/walk.rs` `r8_4_two_units_closer_than_21_20_of_their_radii_push_each_other_half_the_overlap`
- `crates/sim/src/movement/walk.rs` `r8_4_separation_through_the_grid_gives_what_a_loop_over_every_unit_gives`
- `crates/sim/src/state/grid.rs` `r8_4_the_grid_finds_exactly_what_comparing_every_unit_finds`
- `crates/sim/src/movement/walk.rs` `r8_4_a_unit_pushed_past_the_edge_of_the_arena_is_clamped_to_its_radius`
- `crates/sim/src/state/confine.rs` `r8_4_step_4_a_point_in_a_blocked_cell_leaves_through_the_nearest_side`
Partial: as L35, speed is measured by `mech-bench`, not by a test.

**L37, number representation** (change; HR1)
Keeps: fixed-point `Fx` (16.16 in an `i32`) everywhere in the simulation; no floats.
Tests:
- `crates/sim/src/num/fx.rs` `r6_9_multiply_rounds_towards_negative_infinity`
- `crates/sim/src/num/fx.rs` `r6_11_divide_shifts_left_then_divides_truncating_towards_zero`
- `crates/sim/src/num/geom.rs` `r6_13_integer_square_root_rounds_down`
- `crates/sim/tests/ground_rules.rs` `r6_1_sim_has_no_floats`
- `crates/sim/tests/determinism.rs` `the_same_battle_run_twice_gives_the_same_state_at_every_tick`

**L38, randomness** (change; HR10)
Keeps: one seeded generator (xoshiro256++ through SplitMix64) held in the battle state; no global generator.
Tests:
- `crates/sim/src/num/rng.rs` `r6_23_seed_1_gives_the_state_of_the_test_vectors`
- `crates/sim/src/num/rng.rs` `r6_25_three_25_percent_rolls_from_seed_1_fail_fail_succeed`
- `crates/sim/tests/whole_battles.rs` `example_12_with_round_seed_1_an_evading_scout_is_hit_hit_then_dodges`
- `crates/sim/tests/ground_rules.rs` `r6_2_sim_has_no_hidden_inputs`
- `crates/ai/src/draws.rs` `r8_31_the_generator_is_seeded_with_the_ai_seed_of_the_round_and_slot`

**L39, serialization** (change; S10)
Not a behaviour. Keeps: serde with postcard for messages and match files; bincode banned.
Checks:
- `crates/harness/tests/workspace.rs` `section_2_4_the_old_stack_is_not_in_the_dependency_tree`
- `crates/harness/tests/workspace.rs` `section_5_1_each_crate_depends_on_exactly_what_its_row_lists`
- `crates/protocol/tests/match_file.rs` `section_13_3_match_file_round_trips`

**L40, async runtime** (change; S10)
Not a behaviour. Keeps: tokio, only inside `net`.
Checks:
- `crates/harness/tests/workspace.rs` `section_5_1_each_crate_depends_on_exactly_what_its_row_lists`
- `crates/harness/tests/workspace.rs` `section_2_2_every_outside_crate_is_pinned_to_its_exact_version`

**L41, logging** (change; LG1)
Keeps: structured game events as JSON lines for battles, matches and connections, plus diagnostics, in release builds as in debug; an instance name per running copy.
Tests:
- `crates/gamelog/tests/event_json.rs` `every_event_writes_its_name_as_ev`
- `crates/gamelog/tests/files.rs` `each_event_line_has_t_ev_and_instance`
- `crates/session/tests/match_flow.rs` `section_13_2_the_events_of_a_round_in_order`
- `crates/game/src/core/tests.rs` `the_match_is_written_to_the_event_file_and_its_match_file_is_saved_and_kept`
- `crates/gamelog/tests/files.rs` `a_held_lock_moves_the_next_copy_to_instance_2_then_3`
Partial: the tests run in a debug build. The logging code has no debug-only switch (no `debug_assertions` in `gamelog` or the game's log sink); reading the logs of a release-build match is the final review.

**L42, input** (change; ST6)
Keeps: every control a named action in one table, shown in settings and rebindable, saved in the settings file.
Tests:
- `crates/settings/tests/actions.rs` `every_row_matches_the_table_of_the_spec`
- `crates/settings/tests/bindings.rs` `a_conflict_names_the_other_action_and_slot_and_changes_nothing`
- `crates/settings/tests/file.rs` `a_good_binding_entry_replaces_both_slots`
- `crates/ui/src/screens/settings/tests.rs` `section_12_10_change_stages_the_captured_key`
- `crates/game/src/input/tests.rs` `an_action_fires_only_in_the_states_it_is_active_in`
Partial: "rebind a key, relaunch, use it" with the real game is the final review.

### Tools, data sets and documents

**L44, determinism tests** (change; DV1)
Keeps: a headless harness that runs battles from recorded inputs and compares digests across runs, and a two-client rig without a network.
Tests:
- `crates/sim/tests/determinism.rs` `the_same_battle_run_twice_gives_the_same_state_at_every_tick`
- `crates/sim/tests/determinism.rs` `a_copy_of_a_battle_taken_in_the_middle_ends_the_same`
- `crates/harness/tests/verify_command.rs` `section_13_5_a_file_whose_attempts_replay_as_recorded_verifies`
- `crates/harness/tests/run_command.rs` `section_13_5_two_runs_print_the_same_bytes`
- `crates/session/tests/online.rs` `dv2_a_whole_match_is_verified_under_a_fixed_delay_of_500_ms`

**L45, balance documents** (change; S11)
Not a behaviour. Keeps: the numbers in `SPECS.md` section 12, checked by tests; the reasoning in [reference-balance.md](reference-balance.md); the `balance/` folder removed.
Checks:
- `crates/sim/src/data/units.rs` `every_row_matches_section_12_1`
- `crates/sim/src/data/techs.rs` `every_row_has_the_type_kinds_and_stat_changes_of_section_12_3`
- `crates/sim/src/data/constants.rs` `economy_and_match_constants_match_section_12_4`
- the file check `test -f context/reference-balance.md && test ! -e balance`

**L47, root README** (change; P17)
Not a behaviour. Keeps: a README that describes the new game.
Check: read the root `README.md` (the check P17 names); the final review reads it again.

**L49, the `condense-repo` skill** (keep; P18)
Not a behaviour.
Check: `ls .claude/skills/condense-repo` lists `SKILL.md`.

**L55, lost connections** (change; NE4)
Keeps: a defined, logged outcome for a closed connection in every state, and a 60 s waiting allowance per player per match.
Tests:
- `crates/session/tests/online.rs` `section_7_6_a_closed_connection_in_ban_or_build_forfeits_at_once`
- `crates/session/tests/online.rs` `r7_13_a_closed_connection_in_battle_leaves_the_round_not_confirmed`
- `crates/session/tests/online.rs` `r7_14_a_silent_player_is_late_after_5_s_and_gone_after_60_s_more`
- `crates/session/tests/online.rs` `r7_14_the_allowance_only_runs_down_while_a_player_is_late`
- `crates/session/tests/online.rs` `section_7_6_a_client_told_it_is_gone_writes_connection_lost_once`
Partial: killing one real client mid-battle and mid-build is the final review.

**L60, the generator inside the state and everything hashed** (change; HR9, HR10)
Keeps: the battle owns its generator, which is part of the state, its copies and its digest.
Tests:
- `crates/sim/src/state/digest.rs` `hr9_changing_any_field_changes_the_bytes` (changes the generator's words among the other fields)
- `crates/sim/tests/determinism.rs` `a_copy_of_a_battle_taken_in_the_middle_ends_the_same`
- `crates/sim/src/state/tick.rs` `the_same_state_and_seed_give_the_same_bytes_tick_after_tick`
- `crates/sim/tests/whole_battles.rs` `example_12_with_round_seed_1_an_evading_scout_is_hit_hit_then_dodges`

## Open questions

none

## Related

- [legacy.md](legacy.md), [decisions/2026-12-09-legacy-fates.md](decisions/2026-12-09-legacy-fates.md), [definition-of-done.md](definition-of-done.md)
- [deliverables/prototype.md](deliverables/prototype.md), [deliverables/final-review.md](deliverables/final-review.md)
- [reference-balance.md](reference-balance.md)
