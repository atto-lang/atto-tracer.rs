//! Offline causal edge statistics, not inference of unrecorded dependencies.
#![forbid(unsafe_code)]
use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Event { pub id: u64, pub tick: u64, pub cause: Option<u64> }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error { Budget, Identity, Order, UnknownCause, Overflow }
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Summary {
    pub events: usize,
    pub roots: usize,
    pub edges: usize,
    pub max_recorded_depth: usize,
    pub sum_edge_ticks: u128,
    pub max_edge_ticks: u64,
}
/// Only previously observed causal parents are accepted. Tick differences
/// are not CPU time, nanoseconds, critical-path duration, or proof of
/// concurrency. Missing causes are roots in the recorded projection only.
pub fn summarize(events: &[Event], max_events: usize) -> Result<Summary, Error> {
    if events.len() > max_events || events.len() > 100_000 { return Err(Error::Budget); }
    let mut seen = BTreeMap::<u64,(u64,usize)>::new();
    let mut last = None;
    let mut s = Summary::default();
    for e in events {
        if e.id == 0 || seen.contains_key(&e.id) { return Err(Error::Identity); }
        if last.is_some_and(|tick| e.tick < tick) { return Err(Error::Order); }
        let depth = if let Some(parent) = e.cause {
            let &(tick, depth) = seen.get(&parent).ok_or(Error::UnknownCause)?;
            let delta = e.tick.checked_sub(tick).ok_or(Error::Order)?;
            s.edges += 1;
            s.sum_edge_ticks = s.sum_edge_ticks.checked_add(u128::from(delta)).ok_or(Error::Overflow)?;
            s.max_edge_ticks = s.max_edge_ticks.max(delta);
            depth.checked_add(1).ok_or(Error::Overflow)?
        } else {
            s.roots += 1;
            0
        };
        s.max_recorded_depth = s.max_recorded_depth.max(depth);
        seen.insert(e.id,(e.tick,depth));
        last = Some(e.tick);
        s.events += 1;
    }
    Ok(s)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn e(id:u64,tick:u64,cause:Option<u64>)->Event { Event{id,tick,cause} }
    #[test]
    fn branching_equal_ticks_and_nonmonotonic_ids() {
        let s=summarize(&[e(9,0,None),e(2,0,Some(9)),e(3,7,Some(2)),e(1,7,Some(9))],4).unwrap();
        assert_eq!(s,Summary{events:4,roots:1,edges:3,max_recorded_depth:2,sum_edge_ticks:14,max_edge_ticks:7});
    }
    #[test]
    fn rejects_invalid_history() {
        assert_eq!(summarize(&[e(1,0,Some(1))],1),Err(Error::UnknownCause));
        assert_eq!(summarize(&[e(1,1,None),e(2,0,Some(1))],2),Err(Error::Order));
        assert_eq!(summarize(&[e(1,0,None),e(1,0,None)],2),Err(Error::Identity));
        assert_eq!(summarize(&[e(0,0,None)],1),Err(Error::Identity));
        assert_eq!(summarize(&[e(1,0,None)],0),Err(Error::Budget));
    }
    #[test]
    fn exhaustive_four_event_forests() {
        for b in 0..2 {for c in 0..3 {for d in 0..4 {
            let parents=[0,b,c,d];
            let events:Vec<_>=parents.iter().enumerate().map(|(i,&p)|e(i as u64+1,i as u64,(p!=0).then_some(p as u64))).collect();
            let s=summarize(&events,4).unwrap();
            let mut depths=[0usize;4];
            for i in 1..4 {if parents[i]!=0 {depths[i]=depths[parents[i]-1]+1;}}
            assert_eq!(s.max_recorded_depth,*depths.iter().max().unwrap());
            assert_eq!(s.roots+s.edges,4);
            assert_eq!(s.roots,parents.iter().filter(|&&p|p==0).count());
        }}}
    }
}
