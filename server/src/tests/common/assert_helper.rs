#![allow(dead_code)]

use std::fmt::Debug;
use std::panic;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use packets::packets::Packet;
use packets::packets_parser::parse;

use crate::server::model::events::client_notification::{AreaNotificationRangeType, Notification};
use crate::server::model::events::persistence_event::PersistenceEvent;
use crate::server::model::tasks_queue::TasksQueue;

pub fn task_queue_contains_event_at_tick<T: PartialEq + Debug + Clone>(task_queue: Arc<TasksQueue<T>>, expected_event: T, tick: usize) {
    let mut events = vec![];
    for _ in 0..=tick {
        events = task_queue
            .pop()
            .unwrap_or_else(|| panic!("Expected task queue to contains events at tick {tick}"));
    }
    for event in events {
        if matches!(&event, _expected_event) {
            assert!(event == expected_event, "Expected {event:?} == {expected_event:?}");
            return;
        }
    }
    assert!(false, "Task queue does not contains event {expected_event:?}");
}
pub fn task_queue_contains_event<T: PartialEq + Debug + Clone>(task_queue: Arc<TasksQueue<T>>, expected_event: T) {
    let mut events = vec![];
    let cloned_task_queue = task_queue.duplicate();
    loop {
        if let Some(tasks) = cloned_task_queue.pop() {
            events.extend(tasks);
        } else {
            break;
        }
    }
    for event in events {
        if matches!(&event, _expected_event) {
            assert!(event == expected_event, "Expected {event:?} == {expected_event:?}");
            return;
        }
    }
    assert!(false, "Task queue does not contains event {expected_event:?}");
}
pub fn task_queue_not_contains_event<T: PartialEq + Debug + Clone>(task_queue: Arc<TasksQueue<T>>, expected_event: T) {
    let mut events = vec![];
    let cloned_task_queue = task_queue.duplicate();
    loop {
        if let Some(tasks) = cloned_task_queue.pop() {
            events.extend(tasks);
        } else {
            break;
        }
    }
    for event in events {
        if matches!(&event, _expected_event) {
            assert!(
                false,
                "Expected {event:?} to not match any event, but matched: {expected_event:?}"
            );
            return;
        }
    }
    assert!(true, "Task queue does not contains event {expected_event:?}");
}

pub fn variance(expectation: u32, variance: usize) -> u32 {
    (variance as f32 / 100_f32).round() as u32 * expectation
}

pub fn assert_vecs_equal<T: std::fmt::Debug + std::cmp::PartialEq>(actual: Vec<T>, mut expected: Vec<T>) {
    let mut not_expected = Vec::new();
    let mut missing = Vec::new();

    // Find elements in vec1 that are missing in vec2
    for elem in &actual {
        if !expected.contains(elem) {
            not_expected.push(elem);
        } else {
            // Remove the matched element from vec2 to prevent multiple matches
            if let Some(pos) = expected.iter().position(|x| x == elem) {
                expected.remove(pos);
            }
        }
    }

    // Remaining elements in vec2 are extra
    missing.extend(expected.iter());
    // Print the results
    if not_expected.is_empty() && missing.is_empty() {
        assert!(true)
    } else {
        if !not_expected.is_empty() {
            assert!(false, "Should not contain following elements: {:?}", not_expected);
        }
        if !missing.is_empty() {
            assert!(false, "Missing expected elements: {:?}", missing);
        }
    }
}

#[macro_export]
macro_rules! assert_eq_with_variance {
    ($variance:expr, $actual:expr, $expected:expr $(,)?) => {
        let _variance = ($variance as f32 / 100 as f32) * $expected as f32;
        assert!($actual as f32 - _variance <= $expected as f32 && $expected as f32 <= $actual as f32 + _variance);
    };
    ($variance:expr,$actual:expr, $expected:expr, $($arg:tt)+) => {
        let _variance = ($variance as f32 / 100 as f32) * $expected as f32;
        assert!($actual as f32 - _variance <= $expected as f32 && $expected as f32 <= $actual as f32 + _variance, $($arg)+);
    }
}
#[macro_export]
macro_rules! eq_with_variance {
    ($variance:expr, $actual:expr, $expected:expr $(,)?) => {
        $actual as f32 - (($variance as f32 / 100 as f32) * $expected as f32) <= $expected as f32
            && $expected as f32 <= $actual as f32 + (($variance as f32 / 100 as f32) * $expected as f32)
    };
}

#[macro_export]
macro_rules! assert_task_queue_contains_event_at_tick {
    ($task_queue:expr, $expected_event:expr, $tick:expr $(,)?) => {
        task_queue_contains_event_at_tick($task_queue.clone(), $expected_event, $tick)
    };
}
#[macro_export]
macro_rules! assert_task_queue_contains_event {
    ($task_queue:expr, $expected_event:expr $(,)?) => {
        task_queue_contains_event($task_queue.clone(), $expected_event)
    };
}
#[macro_export]
macro_rules! assert_task_queue_does_not_contains_event {
    ($task_queue:expr, $expected_event:expr $(,)?) => {
        task_queue_not_contains_event($task_queue.clone(), $expected_event)
    };
}
#[macro_export]
macro_rules! assert_task_queue_is_empty {
    ($task_queue:expr) => {
        assert!(
            $task_queue.is_empty(),
            "Expected task queue to be empty but was not, containing {}",
            $task_queue.content_as_str()
        );
    };
}

#[macro_export]
macro_rules! assert_vec_equals {
    ($actual:expr, $expected:expr) => {
        assert_vecs_equal($actual, $expected);
    };
}

#[derive(Debug)]
pub struct NotificationExpectation<'a> {
    kind: NotificationExpectationKind,
    packets: Vec<SentPacket<'a>>,
    map_name: Option<&'a str>,
    char_id: Option<u32>,
    x: Option<u16>,
    y: Option<u16>,
}

#[derive(Debug)]
pub struct SentPacket<'a> {
    id: &'a str,
    count: Option<usize>,
}

impl<'a> SentPacket<'a> {
    pub fn with_id(id: &'a str) -> Self {
        Self { id, count: None }
    }

    pub fn with_count(id: &'a str, count: usize) -> Self {
        Self { id, count: Some(count) }
    }

    pub fn id(&self) -> &'a str {
        self.id
    }

    pub fn count(&self) -> Option<usize> {
        self.count
    }
}

#[derive(Debug)]
pub enum NotificationExpectationKind {
    Char,
    AreaFov,
    AreaMap,
}

impl<'a> NotificationExpectation<'a> {
    pub fn of_char(char_id: u32, packets: Vec<SentPacket<'a>>) -> Self {
        Self {
            kind: NotificationExpectationKind::Char,
            packets,
            map_name: None,
            char_id: Some(char_id),
            x: None,
            y: None,
        }
    }

    pub fn of_map(map_name: &'a str, packets: Vec<SentPacket<'a>>) -> Self {
        Self {
            kind: NotificationExpectationKind::AreaMap,
            packets,
            map_name: Some(map_name),
            char_id: None,
            x: None,
            y: None,
        }
    }

    pub fn of_fov(x: u16, y: u16, packets: Vec<SentPacket<'a>>) -> Self {
        Self {
            kind: NotificationExpectationKind::AreaFov,
            packets,
            map_name: None,
            char_id: None,
            x: Some(x),
            y: Some(y),
        }
    }
}

pub fn has_sent_notification(notifications: &Vec<Notification>, expectation: NotificationExpectation, packetver: u32) -> bool {
    let res = get_sent_notification(notifications, &expectation, packetver).is_some();
    if !res {
        println!("Can't find {expectation:?} among events below");
        notifications.iter().for_each(|e| {
            println!("  {e:?}");
            e.packet(packetver).display();
        });
    }
    res
}

pub fn get_sent_notification(
    notifications: &Vec<Notification>,
    expectation: &NotificationExpectation,
    packetver: u32,
) -> Option<Notification> {
    let maybe_notification = notifications.iter().find(|sent_notification| match expectation.kind {
        NotificationExpectationKind::Char => {
            if let Notification::Char(sent_char_notification) = sent_notification {
                if expectation.char_id.is_some()
                    && sent_char_notification.char_id() == expectation.char_id.unwrap()
                    && contains_packet(expectation, packetver, sent_char_notification.serialized_packet())
                {
                    return true;
                }
            }
            false
        }
        NotificationExpectationKind::AreaFov => {
            if let Notification::Area(sent_area_notification) = sent_notification {
                if let AreaNotificationRangeType::Fov { x, y, .. } = sent_area_notification.range_type {
                    if expectation.x.is_some()
                        && x == expectation.x.unwrap()
                        && expectation.y.is_some()
                        && y == expectation.y.unwrap()
                        && contains_packet(expectation, packetver, sent_area_notification.serialized_packet())
                    {
                        return true;
                    }
                }
            }
            false
        }
        NotificationExpectationKind::AreaMap => {
            if let Notification::Area(sent_area_map_notification) = sent_notification {
                if matches!(sent_area_map_notification.range_type, AreaNotificationRangeType::Map)
                    && expectation.map_name.is_some()
                    && sent_area_map_notification.map_name.as_str() == expectation.map_name.unwrap()
                    && contains_packet(expectation, packetver, sent_area_map_notification.serialized_packet())
                {
                    return true;
                }
            }
            false
        }
    });
    maybe_notification.cloned()
}

pub fn has_sent_persistence_event(persistence_events: &Vec<PersistenceEvent>, persistence_event: PersistenceEvent) -> bool {
    let res = persistence_events.iter().any(|sent_persistence_event| {
        if matches!(&persistence_event, _sent_persistence_event) {
            persistence_event == *sent_persistence_event
        } else {
            false
        }
    });
    if !res {
        println!("Can't find {persistence_event:?} among events below");
        persistence_events.iter().for_each(|e| println!("  {e:?}"));
    }
    res
}

// Events are recorded by background threads, they may not be visible yet when the test asserts
pub fn wait_until(condition: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(1);
    while !condition() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
}

#[macro_export]
macro_rules! assert_sent_packet_in_current_packetver {
    ($context:expr, $expectation:expr $(,)?) => {{
        let expectation = $expectation;
        let packetver = GlobalConfigService::instance().packetver();
        $crate::tests::common::assert_helper::wait_until(|| {
            $crate::tests::common::assert_helper::get_sent_notification(
                $context.test_context.received_notification().lock().unwrap().as_ref(),
                &expectation,
                packetver,
            )
            .is_some()
        });
        assert!(has_sent_notification(
            $context.test_context.received_notification().lock().unwrap().as_ref(),
            expectation,
            packetver
        ));
    }};
}
#[macro_export]
macro_rules! assert_not_sent_packet_in_current_packetver {
    ($context:expr, $expectation:expr $(,)?) => {
        assert!(!has_sent_notification(
            $context.test_context.received_notification().lock().unwrap().as_ref(),
            $expectation,
            GlobalConfigService::instance().packetver()
        ));
    };
}
#[macro_export]
macro_rules! assert_sent_persistence_event {
    ($context:expr, $expectation:expr $(,)?) => {{
        let expectation = $expectation;
        $crate::tests::common::assert_helper::wait_until(|| {
            $context
                .test_context
                .received_persistence_events()
                .lock()
                .unwrap()
                .contains(&expectation)
        });
        assert!(has_sent_persistence_event(
            $context.test_context.received_persistence_events().lock().unwrap().as_ref(),
            expectation
        ));
    }};
}

fn contains_packet(expectation: &NotificationExpectation, packetver: u32, bytes: &Vec<u8>) -> bool {
    if bytes.is_empty() {
        return false;
    }
    let packets = parse_packet(bytes, packetver);
    for expectation_packet in expectation.packets.iter() {
        let mut i = 0;
        for packet in packets.iter() {
            if expectation_packet.id() == packet.id(packetver) {
                i += 1;
                if let Some(count) = expectation_packet.count {
                    if i == count {
                        return true;
                    }
                } else {
                    return true;
                }
            }
        }
    }
    false
}

fn parse_packet(bytes: &[u8], packetver: u32) -> Vec<Box<dyn Packet>> {
    let mut buffer = [0_u8; 20048];
    if bytes.len() < 2 {
        return vec![];
    }
    if bytes.len() > buffer.len() {
        std::panic!("Bulk of packet is greater {} than buffer {}", bytes.len(), buffer.len());
    }
    for (i, byte) in bytes.iter().enumerate() {
        if i >= buffer.len() {
            break;
        }
        buffer[i] = *byte;
    }
    let bytes_read = bytes.len();
    let packet = parse(&buffer[..bytes.len()], packetver);
    let mut parsed_packets = vec![];
    if packet.raw().len() < bytes_read {
        let mut offset = 0;
        while offset < bytes_read {
            let result = panic::catch_unwind(|| parse(&buffer[offset..bytes_read], packetver));
            if let Ok(packet) = result {
                offset += packet.raw().len();
                parsed_packets.push(packet);
            } else {
                break;
            }
        }
    } else {
        parsed_packets.push(packet);
    }
    parsed_packets
}
