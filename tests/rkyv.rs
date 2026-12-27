//! Archive quantities without allocating or storing runtime unit tags.
#![cfg(all(feature = "rkyv", feature = "f32", feature = "si"))]

use core::mem::{size_of, MaybeUninit};
use rkyv::api::low::{access, deserialize, from_bytes, to_bytes_in_with_alloc, LowDeserializer};
use rkyv::rancor::Failure;
use rkyv::ser::{allocator::SubAllocator, writer::Buffer};
use rkyv::util::Align;
use rkyv::{Archive, Archived, Deserialize, Serialize};
use uom::si::f32::{Length, Time};
use uom::si::length::{kilometer, meter};
use uom::si::time::second;

static_assertions::assert_not_impl_any!(Archived<Length>: Deserialize<Time, LowDeserializer<Failure>>);

#[test]
fn archives_only_the_base_value() {
    let length = Length::new::<kilometer>(1.25);
    let mut output = Align([MaybeUninit::<u8>::uninit(); size_of::<f32>()]);
    let bytes = to_bytes_in_with_alloc::<_, _, Failure>(
        &length,
        Buffer::from(&mut *output),
        SubAllocator::new(&mut []),
    )
    .unwrap();

    assert_eq!(bytes.len(), size_of::<f32>());
    let archived = access::<Archived<Length>, Failure>(&bytes).unwrap();
    assert_eq!(archived.value, 1250.0);
    let restored = deserialize::<Length, Failure>(archived).unwrap();
    assert_eq!(restored.get::<meter>(), 1250.0);
    assert_eq!(restored.get::<kilometer>(), 1.25);
    assert!(access::<Archived<Length>, Failure>(&bytes[..3]).is_err());
}

#[test]
fn round_trips_quantities_in_a_record() {
    #[derive(Archive, Serialize, Deserialize)]
    struct Reading {
        // Avoid redundant concrete bounds in the generated layout check on older compilers.
        #[rkyv(omit_bounds)]
        distance: Length,
        #[rkyv(omit_bounds)]
        elapsed: Time,
    }

    let reading =
        Reading { distance: Length::new::<meter>(-4.5), elapsed: Time::new::<second>(0.25) };
    let mut output = Align([MaybeUninit::<u8>::uninit(); 2 * size_of::<f32>()]);
    let bytes = to_bytes_in_with_alloc::<_, _, Failure>(
        &reading,
        Buffer::from(&mut *output),
        SubAllocator::new(&mut []),
    )
    .unwrap();

    let restored = from_bytes::<Reading, Failure>(&bytes).unwrap();
    assert_eq!(restored.distance, reading.distance);
    assert_eq!(restored.elapsed, reading.elapsed);
}
