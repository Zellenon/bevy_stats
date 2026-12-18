use bevy::prelude::*;

use pool::{ensure_max_stat, ensure_max_stat_with_percentage};
pub use pool::{Pool, RPGPool};
use stat::{
    update_modded_stats_addmul, update_modded_stats_avediff, update_modded_stats_muladd,
    update_modded_stats_sumdiff,
};
pub use stat::{RPGStat, Stat};
pub use stat_mod::{PoolChangeMessage, StatChangeMessage};
use systems::change_pool;

pub mod mod_solvers;
pub mod pool;
pub mod stat;
pub mod stat_change;
pub mod stat_mod;
pub mod systems;

#[derive(Debug, Reflect, PartialEq, Eq, Clone, Copy)]
pub struct StatPlugin;

impl Plugin for StatPlugin {
    fn build(&self, app: &mut App) {
        //running this
    }
}

pub trait StatRegisterable {
    fn register_stat<T: RPGStat + TypePath>(&mut self) -> &mut App;
    fn register_pool<T: RPGPool + TypePath>(&mut self) -> &mut App;
}

impl StatRegisterable for App {
    fn register_stat<T: RPGStat + TypePath>(&mut self) -> &mut App {
        self.register_type::<Stat<T>>();
        self.add_message::<StatChangeMessage<T>>();

        match T::modstyle() {
            ModStyle::AddMul => {
                self.add_systems(Update, update_modded_stats_addmul::<T>);
            }
            ModStyle::MulAdd => {
                self.add_systems(Update, update_modded_stats_muladd::<T>);
            }
            ModStyle::AverageDifferences => {
                self.add_systems(Update, update_modded_stats_avediff::<T>);
            }
            ModStyle::SumDifferences => {
                self.add_systems(Update, update_modded_stats_sumdiff::<T>);
            }
        }
        return self;
    }

    fn register_pool<T: RPGPool + TypePath>(&mut self) -> &mut App {
        self.register_stat::<T>();
        self.register_type::<Pool<T>>();
        self.add_message::<PoolChangeMessage<T>>();

        self.add_systems(
            Update,
            (
                change_pool::<T>,
                ensure_max_stat::<T>,
                ensure_max_stat_with_percentage::<T>,
            ),
        );
        return self;
    }
}

#[macro_export]
macro_rules! DeclarePools {
    ($($a:ident),*) => {
        $(
        #[derive(Reflect, Clone, Copy)]
        pub struct $a;
        impl RPGStat for $a {}
        impl RPGPool for $a {}
        )*
    };
}

#[macro_export]
macro_rules! DeclareStat {
    ($($a:ident),*) => {
        $(
        #[derive(Reflect, Clone, Copy)]
        pub struct $a;
        impl RPGStat for $a {}
        )*
    };
}
