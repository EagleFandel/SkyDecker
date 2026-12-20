use super::*;

pub(super) const FRAME: Duration = Duration::from_millis(40);
type Point = (i32, i32);
const ACTION_TTL: Duration = Duration::from_secs(2);

/// One pending sample per kind, in sequence order. The producer only tries
/// the lock once and never sends an animation request to the command queue.
#[derive(Default)]
pub(super) struct FeedbackInbox {
    generation: u64,
    seq: Option<u64>,
    pending: Vec<HudCue>,
}

impl FeedbackInbox {
    pub(super) fn push(&mut self, cue: HudCue) {
        if cue.generation_id != self.generation || self.seq.is_some_and(|seq| seq >= cue.seq) {
            return;
        }
        self.seq = Some(cue.seq);
        self.pending
            .retain(|old| std::mem::discriminant(&old.kind) != std::mem::discriminant(&cue.kind));
        self.pending.push(cue);
    }

    pub(super) fn drain(&mut self, generation: u64) -> Vec<HudCue> {
        if generation != self.generation {
            self.generation = generation;
            self.seq = None;
            self.pending.clear();
        }
        std::mem::take(&mut self.pending)
    }
}

#[derive(Default, PartialEq)]
pub(in crate::overlay) struct Cues {
    pub pointer: Option<Point>,
    pub target: Option<(HudTarget, f32)>,
    pub drag: Option<(Point, Point)>,
    pub ripple: Option<(Point, f32)>,
    pub shortcut: Option<String>,
    /// One badge slot under the pill: a live metric takes priority over a
    /// transient key chord.
    pub badge: Option<String>,
    pub agent_pointer: Option<Point>,
}

#[derive(Default)]
pub(super) struct Animation {
    pub partial: String,
    phase: Option<(HudPhase, Instant)>,
    target: Option<(HudTarget, Instant)>,
    finished: Option<Instant>,
    drag: Option<(Point, Point, Instant)>,
    click: Option<(Point, Instant)>,
    agent_pointer: Option<(Point, Instant)>,
    preview_pointer: Option<Point>,
    shortcut: Option<(String, Instant)>,
    /// Latest measured throughput/ASR badge. It persists until the next
    /// reading or a generation reset, so the number stays readable after a turn.
    pub metrics: Option<String>,
}

impl Animation {
    pub(super) fn accept(&mut self, state: &PillState, cue: HudCue, partial_canvas: bool) {
        // A HUD-only preview cursor is stateful: it outlives ActionFinished,
        // turn completion and TTLs until the next preview position or reset.
        if let HudCueKind::AgentPointer { at } = cue.kind {
            self.preview_pointer = Some(at);
            self.finished = None;
            return;
        }
        if let HudCueKind::Metrics(text) = cue.kind {
            self.metrics = (!text.is_empty()).then_some(text);
            return;
        }
        if *state == PillState::Listening {
            if let HudCueKind::Partial(text) = cue.kind {
                self.partial = text;
            }
            return;
        }
        if *state != PillState::Running {
            return;
        }
        match cue.kind {
            HudCueKind::Partial(_) | HudCueKind::AgentPointer { .. } | HudCueKind::Metrics(_) => {}
            HudCueKind::Phase(p) => {
                self.phase = Some((p, cue.at));
                if p != HudPhase::Dragging {
                    self.drag = None;
                }
            }
            HudCueKind::Target(t) => {
                self.target = Some((t, cue.at));
                if partial_canvas {
                    self.agent_pointer = Some((t.point, cue.at));
                }
                self.finished = None;
            }
            HudCueKind::Drag { from, to } => {
                if !partial_canvas {
                    if self.drag.is_none() {
                        self.agent_pointer = Some((from, cue.at));
                        self.drag = Some((from, to, cue.at));
                    } else if let Some((origin, _, at)) = &mut self.drag
                        && *origin == from
                    {
                        *at = cue.at;
                    }
                } else {
                    self.agent_pointer = Some((to, cue.at));
                    self.drag = Some((from, to, cue.at));
                }
            }
            HudCueKind::Click { at } => {
                self.agent_pointer = Some((at, cue.at));
                self.click = Some((at, cue.at));
            }
            HudCueKind::Shortcut(text) => self.shortcut = Some((text, cue.at)),
            HudCueKind::ActionFinished => {
                self.drag = None;
                self.agent_pointer = None;
                self.finished = Some(cue.at);
                self.phase = None;
            }
        }
    }

    pub(super) fn finish_turn(&mut self) {
        *self = Self {
            agent_pointer: self.agent_pointer,
            preview_pointer: self.preview_pointer,
            click: self.click,
            shortcut: self.shortcut.take(),
            metrics: self.metrics.take(),
            ..Self::default()
        };
    }

    pub(super) fn reset_turn(&mut self) {
        let preview_pointer = self.preview_pointer;
        *self = Self {
            preview_pointer,
            ..Self::default()
        };
    }

    pub(super) fn phase(&self) -> Option<HudPhase> {
        self.phase.map(|(phase, _)| phase)
    }

    pub(super) fn expire_phase(&mut self, now: Instant) -> bool {
        self.phase
            .take_if(|(_, at)| now.saturating_duration_since(*at) >= ACTION_TTL)
            .is_some()
    }

    pub(super) fn active(&self) -> bool {
        self.metrics.is_some()
            || self.preview_pointer.is_some()
            || self.agent_pointer.is_some()
            || self.target.is_some()
            || self.click.is_some()
            || self.shortcut.is_some()
            || self.drag.is_some()
            || self.phase.is_some()
    }

    pub(super) fn cues(&mut self, now: Instant, animate: bool) -> Cues {
        let elapsed = |start| now.saturating_duration_since(start).as_secs_f32();
        let fade = self.finished.map_or(0., |t| elapsed(t) / 0.22);
        // The inbox is deliberately lossy. Bound stale locks even if the
        // verifier stalls or ActionFinished is dropped.
        if self
            .drag
            .is_some_and(|(_, _, at)| now.saturating_duration_since(at) >= ACTION_TTL)
        {
            self.drag = None;
        }
        if fade >= 1.
            || self
                .target
                .is_some_and(|(_, at)| now.saturating_duration_since(at) >= ACTION_TTL)
        {
            self.target = None;
        }
        if self.click.is_some_and(|(_, t)| elapsed(t) >= 0.32) {
            self.click = None;
        }
        if self.agent_pointer.is_some_and(|(_, t)| elapsed(t) >= 0.32) {
            self.agent_pointer = None;
        }
        if fade >= 1. {
            self.agent_pointer = None;
        }
        if self
            .shortcut
            .as_ref()
            .is_some_and(|(_, t)| elapsed(*t) >= 1.1)
        {
            self.shortcut = None;
        }
        Cues {
            pointer: None,
            target: self
                .target
                .map(|(target, _)| (target, if animate { 1. - fade } else { 1. })),
            drag: self.drag.map(|(from, to, _)| (from, to)),
            ripple: self
                .click
                .map(|(point, t)| (point, if animate { elapsed(t) / 0.32 } else { 0.25 })),
            shortcut: self.shortcut.as_ref().map(|(s, _)| s.clone()),
            badge: self
                .metrics
                .clone()
                .or_else(|| self.shortcut.as_ref().map(|(s, _)| s.clone())),
            agent_pointer: self
                .preview_pointer
                .or_else(|| self.agent_pointer.map(|(point, _)| point)),
        }
    }
}

/// Restore the previous patches from the immutable annotation layer before
/// painting any new marks. A distant jump never dirties the gap between them.
pub(super) struct Canvas {
    base: Pixmap,
    pub pixels: Pixmap,
    previous: Vec<Rect>,
    cues: Cues,
    under_cursor: Option<(Rect, Pixmap)>,
    geometry: Option<(Rect, Rect, f32)>,
}

impl Canvas {
    pub(super) fn new(base: Pixmap) -> Self {
        Self {
            pixels: base.clone(),
            base,
            previous: Vec::new(),
            cues: Cues::default(),
            under_cursor: None,
            geometry: None,
        }
    }

    pub(super) fn update(
        &mut self,
        renderer: &mut Renderer,
        cues: Cues,
        workspace: Rect,
        layout: &PillLayout,
    ) -> Vec<Rect> {
        let moved = self.cues.pointer != cues.pointer;
        let geometry = (layout.bounds, layout.host, layout.scale);
        let dock_changed = self.geometry.replace(geometry) != Some(geometry);
        self.cues.pointer = cues.pointer;
        let repaint = self.cues != cues || dock_changed;
        if !moved && !repaint {
            return vec![];
        }
        let mut damage = Vec::new();
        if let Some((area, patch)) = self.under_cursor.take() {
            self.restore_patch(area, &patch);
            damage.push(area);
        }
        if repaint {
            let stride = self.base.width() as usize;
            for r in self.previous.drain(..) {
                for y in r.y as usize..r.y as usize + r.height as usize {
                    let start = y * stride + r.x as usize;
                    let range = start..start + r.width as usize;
                    self.pixels.pixels_mut()[range.clone()]
                        .copy_from_slice(&self.base.pixels()[range]);
                }
                damage.push(r);
            }
            self.previous = renderer.cues(&mut self.pixels, &cues, workspace, layout);
            for r in &self.previous {
                if !damage.contains(r) {
                    damage.push(*r);
                }
            }
        }
        if let Some(point) = cues.pointer {
            self.under_cursor = render::halo(&mut self.pixels, point, workspace, layout.scale);
            if let Some((r, _)) = &self.under_cursor
                && !damage.contains(r)
            {
                damage.push(*r);
            }
        }
        self.cues = cues;
        damage
    }

    fn restore_patch(&mut self, area: Rect, patch: &Pixmap) {
        let stride = self.pixels.width() as usize;
        for (row, src) in patch.pixels().chunks(area.width as usize).enumerate() {
            let start = (area.y as usize + row) * stride + area.x as usize;
            self.pixels.pixels_mut()[start..start + src.len()].copy_from_slice(src);
        }
    }
}
