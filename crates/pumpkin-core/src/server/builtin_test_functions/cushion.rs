use pumpkin_data::{Block, BlockDirection, item::Item, item_stack::ItemStack};
use pumpkin_gametest::{GameTestContext, GameTestError, GameTestResult};
use pumpkin_util::{
    GameMode,
    math::{position::BlockPos, vector3::Vector3},
};

use crate::{
    block::registry::BlockActionResult,
    item::{ItemBehaviour, items::cushion::CushionItem},
    server::server_test_manager::server_world,
};

pub(super) async fn test_cushion_placement_in_fire(test: GameTestContext) -> GameTestResult<()> {
    test.set_dimensions(7, 4, 3).await?;
    test.build_floor(7, 3, &Block::NETHERRACK).await?;
    test.set_block_default(&BlockPos::new(6, 1, 1), &Block::FIRE)
        .await?;
    let simulated = test
        .spawn_simulated_player(
            "CushionTester",
            Vector3::new(0.5, 1.0, 0.5),
            GameMode::Survival,
        )
        .await?;
    let world = server_world(&test)?;
    let server = world
        .server
        .upgrade()
        .ok_or_else(|| GameTestError::World("Server stopped".to_string()))?;
    let player = world
        .get_player_by_id(simulated.entity_id())
        .ok_or_else(|| GameTestError::World("Player missing".to_string()))?;

    for (x, block) in [(1, &Block::FIRE), (3, &Block::SOUL_FIRE), (5, &Block::AIR)] {
        let floor = BlockPos::new(x, 0, 1);
        if block == &Block::SOUL_FIRE {
            test.set_block_default(&floor, &Block::SOUL_SOIL).await?;
        }
        test.set_block_default(&BlockPos::new(x, 1, 1), block)
            .await?;
        let mut stack = ItemStack::new(2, &Item::RED_CUSHION);
        let result = CushionItem.use_on_block(
            &mut stack,
            &player,
            test.absolute_pos(&floor),
            BlockDirection::Up,
            Vector3::new(0.5, 1.0, 0.5),
            &Block::NETHERRACK,
            &server,
        );
        test.assert_true(
            matches!(result, BlockActionResult::Success),
            "Cushion placement failed",
        )?;
        test.assert_true(
            stack.item_count == 1,
            "Placement did not consume one cushion",
        )?;
        test.assert_entities_present("minecraft:cushion", usize::from(block == &Block::AIR))
            .await?;
    }
    test.assert_item_entity_count("minecraft:red_cushion", &BlockPos::new(3, 1, 1), 3.0, 2)
        .await?;
    test.succeed();
    Ok(())
}
