//! The layout tree persists between frames; these check that every kind of
//! change still re-lays out correctly (nothing stale is reused).

use charis_ui::prelude::*;

#[derive(Default)]
struct L {
    label: String,
    wide: bool,
    swap: bool,
    extra: usize,
}

#[derive(Clone, Debug)]
enum Msg {}

impl App for L {
    type Msg = Msg;
    fn update(&mut self, _: Msg, _: &mut Cx<Msg>) {}
    fn view(&self) -> Element<Msg> {
        let chip = row().id("chip").px(8.0).bg(hex("#333")).child(text(self.label.clone()));
        let boxy = div().id("box").h(20.0).w(if self.wide { 300.0 } else { 100.0 }).bg(hex("#444"));
        let moved = div().id("moved").w(50.0).h(10.0);
        let (a, b) = if self.swap {
            (row().id("a").child(div().w(10.0).h(10.0)), row().id("b").child(moved))
        } else {
            (row().id("a").child(moved), row().id("b").child(div().w(10.0).h(10.0)))
        };
        col()
            .items(Align::Start)
            .child(row().child(chip))
            .child(boxy)
            .child(a)
            .child(b)
            .child(col().id("list").children((0..self.extra).map(|i| text(format!("line {i}")).h(20.0))))
    }
}

fn frame(h: &mut Headless<L>, f: impl FnOnce(&mut L)) {
    f(&mut h.rt.app);
    h.rt.invalidate();
    h.advance(0.016);
}

#[test]
fn text_changes_resize_their_ancestors() {
    let mut h = Headless::new(L { label: "hi".into(), ..Default::default() }, 600.0, 400.0, 1.0);
    h.settle();
    let small = h.rt.rect_of("chip").unwrap().w;
    frame(&mut h, |a| a.label = "a much longer label than before".into());
    let big = h.rt.rect_of("chip").unwrap().w;
    assert!(big > small + 100.0, "{small} -> {big}");
    frame(&mut h, |a| a.label = "hi".into());
    assert_eq!(h.rt.rect_of("chip").unwrap().w, small);
}

#[test]
fn style_changes_apply() {
    let mut h = Headless::new(L::default(), 600.0, 400.0, 1.0);
    h.settle();
    assert_eq!(h.rt.rect_of("box").unwrap().w, 100.0);
    frame(&mut h, |a| a.wide = true);
    assert_eq!(h.rt.rect_of("box").unwrap().w, 300.0);
}

#[test]
fn elements_moving_between_parents_and_lists_growing() {
    let mut h = Headless::new(L::default(), 600.0, 400.0, 1.0);
    h.settle();
    let a = h.rt.rect_of("a").unwrap();
    assert_eq!(a.w, 50.0);
    frame(&mut h, |a| a.swap = true);
    assert_eq!(h.rt.rect_of("a").unwrap().w, 10.0);
    assert_eq!(h.rt.rect_of("b").unwrap().w, 50.0);
    frame(&mut h, |a| a.swap = false);
    assert_eq!(h.rt.rect_of("a").unwrap().w, 50.0);

    frame(&mut h, |a| a.extra = 5);
    assert_eq!(h.rt.rect_of("list").unwrap().h, 100.0);
    frame(&mut h, |a| a.extra = 2);
    assert_eq!(h.rt.rect_of("list").unwrap().h, 40.0);
    assert!(h.rt.rect_of_text("line 4").is_none());
    frame(&mut h, |a| a.extra = 3);
    assert_eq!(h.rt.rect_of("list").unwrap().h, 60.0);
}

#[test]
fn window_resize_relayouts() {
    let mut h = Headless::new(L::default(), 600.0, 400.0, 1.0);
    h.settle();
    h.rt.resize(Size::new(300.0, 200.0), 1.0);
    h.advance(0.016);
    assert_eq!(h.rt.rect_of("__root").map(|r| r.w), Some(300.0));
}

/// A box whose children come and go, optionally inside a hidden parent.
#[derive(Default)]
struct Badges {
    absolute: bool,
    label: bool,
    hide: bool,
}

impl App for Badges {
    type Msg = Msg;
    fn update(&mut self, _: Msg, _: &mut Cx<Msg>) {}
    fn view(&self) -> Element<Msg> {
        let mut holder = div().id("holder").w(100.0).h(50.0);
        if self.label {
            holder = holder.child(div().w(10.0).h(10.0));
        }
        if self.absolute {
            holder = holder.child(div().id("badge").absolute().top(4.0).right(6.0).w(20.0).h(10.0));
        }
        col().child(div().hidden(self.hide).child(holder))
    }
}

#[test]
fn removed_absolute_children_leave_the_layout() {
    // Both an empty box and a box in a hidden parent must forget the child.
    for (label, hide) in [(false, false), (true, true)] {
        let mut h = Headless::new(Badges { absolute: true, label, hide: false }, 600.0, 400.0, 1.0);
        h.settle();
        assert_eq!(h.rt.rect_of("badge"), Some(Rect::new(74.0, 4.0, 20.0, 10.0)));
        h.rt.app.absolute = false;
        h.rt.app.hide = hide;
        h.rt.invalidate();
        h.advance(0.016);
        assert_eq!(h.rt.rect_of("badge"), None);
        h.rt.app.absolute = true;
        h.rt.app.hide = false;
        h.rt.invalidate();
        h.advance(0.016);
        assert_eq!(h.rt.rect_of("badge"), Some(Rect::new(74.0, 4.0, 20.0, 10.0)));
    }
}

struct HalfPixels;

impl App for HalfPixels {
    type Msg = Msg;
    fn update(&mut self, _: Msg, _: &mut Cx<Msg>) {}
    fn view(&self) -> Element<Msg> {
        let button = |id, icon| div().id(id).center().square(20.0).child(div().id(icon).square(13.0));
        row()
            .items(Align::Start)
            .child(button("b1", "i1"))
            .child(div().w(10.5).h(1.0).shrink(0.0))
            .child(button("b2", "i2"))
    }
}

#[test]
fn centered_children_do_not_depend_on_the_parent_position() {
    let mut h = Headless::new(HalfPixels, 600.0, 400.0, 1.0);
    h.settle();
    let offset = |b, i| h.rt.rect_of(i).unwrap().x - h.rt.rect_of(b).unwrap().x;
    assert_eq!(offset("b1", "i1"), 4.0);
    assert_eq!(offset("b2", "i2"), 4.0);
}
