use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use pumpkin_util::{
    math::position::BlockPos,
    random::{RandomGenerator, xoroshiro128::Xoroshiro},
};
use pumpkin_world::generation::feature::placed_features::SquarePlacementModifier;

thread_local! {
    static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
}

struct CountAllocator;

// SAFETY: allocation and deallocation are delegated to System with unchanged arguments.
unsafe impl GlobalAlloc for CountAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get().map(|n| n + 1)));
        // SAFETY: the caller supplies the GlobalAlloc layout contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr and layout are forwarded unchanged to the original allocator.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get().map(|n| n + 1)));
        // SAFETY: the caller supplies the GlobalAlloc reallocation contract.
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[global_allocator]
static ALLOC: CountAllocator = CountAllocator;

#[test]
fn square_modifier_does_not_allocate_per_position() {
    let mut random = RandomGenerator::Xoroshiro(Xoroshiro::from_seed(42));
    let mut checksum = 0i64;
    ALLOCATIONS.with(|count| count.set(Some(0)));
    for _ in 0..1000 {
        let positions = std::hint::black_box(SquarePlacementModifier::get_positions(
            &mut random,
            BlockPos::new(0, 64, 0),
        ));
        for pos in positions {
            checksum = checksum
                .wrapping_mul(31)
                .wrapping_add(i64::from(pos.0.x * 17 + pos.0.z));
        }
    }
    let allocations = ALLOCATIONS.with(|count| count.replace(None));
    std::hint::black_box(checksum);
    assert_eq!(allocations, Some(0));
}
