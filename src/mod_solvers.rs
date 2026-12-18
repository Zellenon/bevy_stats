use crate::stat_change::StatChange;

type ModSolver = Fn(f32, Vec<StatChange>) -> f32;

static fn modifier_order(order: Vec<ChangeType>) -> impl ModSolver {
    move |original: f32, mods: Vec<StatChange>| {
        let map: HashMap<_,_> = mods.iter().map(|w: StatChange| {
            let StatChange { mod_type, value } = w;
            (mod_type, value)
        })
    }
}
