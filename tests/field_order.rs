//! Independent rectangular field-order fixture; no arbitrary buffer strides.
use std::alloc::System;

use aequitas::Quantity;
use aequitas::systems::si::{
    dimensions,
    quantities::{Length, Time},
};
use harmonia::{ColumnMajor, FieldEnvelope, GridGeometry, GridPlacement, RowMajor};
use horae::time::Instant;
use mnemosyne::counting::{AllocationDelta, CountingAllocator, measure};

#[global_allocator]
static ALLOCATOR: CountingAllocator<System> = CountingAllocator::new(System);

#[test]
fn rectangular_declared_orders_preserve_borrow_and_cell_identity() {
    let geometry = GridGeometry::try_new(
        [2, 3],
        GridPlacement {
            spacing: [Length::from_base(1.0); 2],
            origin: [Length::from_base(0.0); 2],
        },
        [[1.0, 0.0], [0.0, 1.0]],
    )
    .expect("two-by-three identity frame");
    let time = Instant::new(Time::from_base(0.0)).expect("finite instant");
    let row =
        [0.0, 1.0, 2.0, 10.0, 11.0, 12.0].map(Quantity::<f64, dimensions::Intensity>::from_base);
    let column =
        [0.0, 10.0, 1.0, 11.0, 2.0, 12.0].map(Quantity::<f64, dimensions::Intensity>::from_base);
    let (first, row_delta) = measure(|| FieldEnvelope::try_new(&row, geometry, time, RowMajor));
    let (second, column_delta) =
        measure(|| FieldEnvelope::try_new(&column, geometry, time, ColumnMajor));
    let first = first.expect("length matches");
    let second = second.expect("length matches");
    assert_eq!(row_delta, AllocationDelta::default());
    assert_eq!(column_delta, AllocationDelta::default());
    assert_eq!(row.iter().zip(column).filter(|(r, c)| **r != *c).count(), 4);
    assert_eq!(first.values().as_ptr(), row.as_ptr());
    assert_eq!(second.values().as_ptr(), column.as_ptr());
    let (row_check, row_delta) = measure(|| first.validate_compatible(&first));
    let (column_check, column_delta) = measure(|| second.validate_compatible(&second));
    assert_eq!(row_check, Ok(()));
    assert_eq!(column_check, Ok(()));
    assert_eq!(row_delta, AllocationDelta::default());
    assert_eq!(column_delta, AllocationDelta::default());
    // A rectangular independent cell oracle; the caller chooses each actual
    // storage order. The two declared orders cannot validate against each other.
    for (i, cells) in [[0.0_f64, 1.0, 2.0], [10.0, 11.0, 12.0]].iter().enumerate() {
        for (j, &cell) in cells.iter().enumerate() {
            let expected = cell.to_bits();
            assert_eq!(first.values()[i * 3 + j].into_base().to_bits(), expected);
            assert_eq!(second.values()[j * 2 + i].into_base().to_bits(), expected);
        }
    }
    assert_eq!(core::mem::size_of::<RowMajor>(), 0);
    assert_eq!(core::mem::size_of::<ColumnMajor>(), 0);
    assert_eq!(
        core::mem::size_of_val(&first),
        core::mem::size_of_val(&second)
    );
    assert_eq!(
        core::mem::size_of_val(&first),
        core::mem::size_of_val(&(row.as_slice(), geometry, time))
    );
}
