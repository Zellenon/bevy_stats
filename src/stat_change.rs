use bevy::prelude::{Component, Entity, Message, Reflect};
use std::marker::PhantomData;

use crate::{RPGPool, RPGStat};

#[derive(PartialOrd, Ord, Debug, Reflect, PartialEq, Eq, Clone, Copy)]
pub enum ChangeType {
    Added,
    Multiplied,
    Floor,
    Ceiling,
    //Other(Send + Sync + Copy + Clone + 'static + Fn(f32) -> f32),
}

#[derive(Component, Debug, Reflect, PartialEq, Clone, Copy)]
pub struct StatChange {
    pub mod_type: ChangeType,
    pub value: f32,
}

impl StatChange {
    pub fn new(value: f32, mod_type: ChangeType) -> Self {
        Self { mod_type, value }
    }

    pub fn offset(value: f32) -> Self {
        Self {
            mod_type: ChangeType::Added,
            value,
        }
    }

    pub fn multiplier(value: f32) -> Self {
        Self {
            mod_type: ChangeType::Multiplied,
            value,
        }
    }
    pub fn apply(&self, stat: f32) -> f32 {
        return match self.mod_type {
            ChangeType::Added => stat + self.value,
            ChangeType::Multiplied => stat * self.value,
            ChangeType::Floor => stat.min(self.value),
            ChangeType::Ceiling => stat.max(self.value),
            //ChangeType::Other(f) => f(stat),
        };
    }
}
