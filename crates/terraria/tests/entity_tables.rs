use terraria::data;

#[test]
fn item_table_matches_oracle_defaults() {
    assert_eq!(data::ITEM_COUNT, 6196);
    let pickaxe = data::item(1).unwrap();
    assert_eq!(pickaxe.pick, 40);
    assert_eq!(pickaxe.damage, 5);
    assert_eq!(pickaxe.use_time, 13);
    let dirt = data::item(2).unwrap();
    assert!(dirt.consumable);
    assert_eq!(dirt.create_tile, 0);
    assert_eq!(dirt.max_stack, 9999);
    assert!(data::item(6196).is_none());
}

#[test]
fn npc_table_matches_oracle_defaults() {
    assert_eq!(data::NPC_COUNT, 697);
    let slime = data::npc(1).unwrap();
    assert_eq!(slime.width, 24);
    assert_eq!(slime.height, 18);
    assert_eq!(slime.life_max, 25);
    assert_eq!(slime.ai_style, 1);
    assert_eq!(slime.scale, 1.0);
    assert!(data::npc(697).is_none());
}
