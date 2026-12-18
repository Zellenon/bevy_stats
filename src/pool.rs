use bevy::{
    prelude::{Commands, Component, Entity, Query, Without},
    reflect::Reflect,
};
use std::marker::PhantomData;

use crate::{RPGStat, Stat};

pub enum PoolModScaleStyle {
    SumChange,
    Percentage,
    NoScale,
}

#[derive(Component, Debug, Reflect, PartialEq, Clone)]
pub struct InitPoolPercentagePolicy {
    pub percentage: f32,
}

pub trait RPGPool: RPGStat {
    fn can_overmax() -> bool {
        false
    }

    fn increase_scaling() -> PoolModScaleStyle {
        PoolModScaleStyle::NoScale
    }

    fn decrease_scaling() -> PoolModScaleStyle {
        PoolModScaleStyle::NoScale
    }
}

#[derive(Component, Debug, Reflect, PartialEq, Clone)]
pub struct Pool<T: Reflect> {
    pub current: f32,
    pub percent: f32,
    #[reflect(ignore)]
    pub _phantom: PhantomData<T>,
}

impl<T: Reflect> Pool<T>
where
    T: RPGPool,
{
    pub fn new(value: f32) -> Self {
        Self {
            current: value,
            percent: 1.0,
            _phantom: PhantomData,
        }
    }
    pub fn current_value(&self) -> f32 {
        self.current
    }
}

pub(crate) fn ensure_max_stat<T: RPGPool>(
    mut commands: Commands,
    query: Query<(Entity, &Pool<T>), (Without<InitPoolPercentagePolicy>, Without<Stat<T>>)>,
) {
    for (entity, pool) in query.iter() {
        commands
            .get_entity(entity)
            .unwrap()
            .insert(Stat::<T>::new(pool.current_value()));
    }
}

pub(crate) fn ensure_max_stat_with_percentage<T: RPGPool>(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Pool<T>, &InitPoolPercentagePolicy), Without<Stat<T>>>,
) {
    for (entity, mut pool, InitPoolPercentagePolicy { percentage }) in query.iter_mut() {
        commands
            .get_entity(entity)
            .unwrap()
            .insert(Stat::<T>::new(pool.current_value()));
        pool.percent = *percentage;
        pool.current *= *percentage;
    }
}
