use gpui::{px, ScrollWheelEvent, TouchPhase};

#[derive(Default)]
pub struct SwipeNav {
    x: f32,
    y: f32,
    active: bool,
}

pub enum Swipe { Back, Forward }

impl SwipeNav {
    pub fn on_scroll(&mut self, ev: &ScrollWheelEvent) -> Option<Swipe> {
        let d = ev.delta.pixel_delta(px(20.));
        match ev.touch_phase {
            TouchPhase::Started => {
                *self = Self { x: f32::from(d.x), y: f32::from(d.y), active: true };
            }
            TouchPhase::Moved if self.active => {
                self.x += f32::from(d.x);
                self.y += f32::from(d.y);
            }
            TouchPhase::Ended if self.active => {
                self.active = false;
                // long enough, and clearly horizontal
                if self.x.abs() > 120. && self.x.abs() > self.y.abs() * 2. {
                    return Some(if self.x > 0. { Swipe::Back } else { Swipe::Forward });
                }
            }
            _ => {}
        }
        None
    }
}
