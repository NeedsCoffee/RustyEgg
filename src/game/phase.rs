//! Resume points replace the BBC call stack in production. Test builds also name interpreter-only addresses.

/// Next unit of work, including host service boundaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    ShowBindings,
    Redefine,
    BeginBinding,
    AskUp,
    #[cfg(test)]
    SaveUp,
    #[cfg(test)]
    AskDown,
    #[cfg(test)]
    SaveDown,
    #[cfg(test)]
    AskLeft,
    #[cfg(test)]
    SaveLeft,
    #[cfg(test)]
    AskRight,
    #[cfg(test)]
    SaveRight,
    #[cfg(test)]
    AskJump,
    #[cfg(test)]
    SaveJump,
    ScanShift,
    CheckShift,
    ScanControl,
    CheckControl,
    ScanKeyboard,
    CheckKeyboard,
    ValidateBinding,
    #[cfg(test)]
    CompareKey,
    #[cfg(test)]
    NextKey,
    RejectBinding,
    #[cfg(test)]
    AcceptBinding,
    ListBindings,
    #[cfg(test)]
    MovementSound,
    EndMovementSound,
    #[cfg(test)]
    PollPause,
    CheckPause,
    PollResume,
    CheckResume,
    CheckQuit,
    PollWhilePaused,
    CheckUnpause,
    ReadControls,
    #[cfg(test)]
    ReadLeft,
    #[cfg(test)]
    ReadDown,
    #[cfg(test)]
    ReadUp,
    #[cfg(test)]
    ReadJump,
    #[cfg(test)]
    EndControls,
    #[cfg(test)]
    PollBinding,
    ApplyBinding,
    ReadClock,
    #[cfg(test)]
    CheckClock,
    #[cfg(test)]
    EndClock,
    #[cfg(test)]
    MovePlayer,
    CollectEgg,
    CollectGrain,
    RankScore,
    FlushKeys,
    DisableEscape,
    ReadName,
    CopyName,
    CommitScore,
    Boot,
    Attract,
    ChoosePlayers,
    AnnouncePlayer,
    Ready,
    StartLevel,
    ClearEscape,
    Input,
    Move,
    PlayFootstep,
    UpdateActors,
    CheckDeath,
    CheckLevel,
    StartBonus,
    AwardBonus,
    ContinueBonus,
    NextLevel,
    Death,
    LoseLife,
    ClearGameOver,
    EnterScore,
    ShowRanking,
    RetirePlayer,
    NextPlayer,
    #[cfg(test)]
    Configure,
    Configured,
    Initialise,
    FirstEnvelope,
    #[cfg(test)]
    SecondEnvelope,
    #[cfg(test)]
    ThirdEnvelope,
    SetPalette,
    #[cfg(test)]
    PlayerPrompt,
    StartTimeout,
    PollPlayers,
    OnePlayer,
    TwoPlayers,
    ThreePlayers,
    FourPlayers,
    StartPlayers,
    Delay,
    #[cfg(test)]
    Title,
    HighScores,
    ScoreInstructions,
    ScoreWait,
    ScoreDemo,
    ScoreDemoWait,
    KeyInstructions,
    KeyWait,
    KeyDemo,
    KeyDemoWait,
    Demo,
    EndDemo,
    #[cfg(test)]
    PollStart,
    CheckStart,
    CheckRedefine,
    RestartTitle,
    MenuInput,
    StartDelay,
    MenuDelay,
    Spawn,
    PlacePlayer,
    DeathSound,
    NextNote,
    SystemRequest,
    KeyboardRequest,
    #[cfg(test)]
    DisplayByte,
    #[cfg(test)]
    TestReturn,
    #[cfg(test)]
    Interpreter(u16),
}

#[cfg(test)]
include!("../../tests/game/phase_trace.rs");

/// Attract screen to resume after the demo.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum DemoScreen {
    #[default]
    Scores,
    Keys,
}

impl DemoScreen {
    /// Select the return phase for this attract screen.
    pub(super) const fn resume(self) -> Phase {
        match self {
            Self::Scores => Phase::ScoreDemo,
            Self::Keys => Phase::KeyDemo,
        }
    }
}

/// Reason for placing the player.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum SpawnDestination {
    Play,
    Demo,
}

impl SpawnDestination {
    /// Resume either the demo or a live round.
    pub(super) const fn resume(self) -> Phase {
        match self {
            Self::Play => Phase::ClearEscape,
            Self::Demo => Phase::EndDemo,
        }
    }
}

/// Screen waiting for the next menu input scan.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum MenuWait {
    Scores,
    Keys,
    ScoreDemo,
    KeyDemo,
}

impl From<MenuWait> for Phase {
    /// Recover the phase associated with a menu wait.
    fn from(wait: MenuWait) -> Self {
        match wait {
            MenuWait::Scores => Self::ScoreWait,
            MenuWait::Keys => Self::KeyWait,
            MenuWait::ScoreDemo => Self::ScoreDemoWait,
            MenuWait::KeyDemo => Self::KeyDemoWait,
        }
    }
}

// Only operations with multiple possible destinations need runtime state.
// Each can be pending at most once, even when a demo pauses for sound or input.
/// Outstanding continuations and indices for multi-step input.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Pending {
    #[cfg(test)]
    pub(super) host: Option<Phase>,
    #[cfg(not(test))]
    pub(super) host: Option<(super::Request, Phase)>,
    #[cfg(test)]
    pub(super) menu: Option<Phase>,
    #[cfg(not(test))]
    pub(super) menu: Option<MenuWait>,
    pub(super) demo: DemoScreen,
    pub(super) spawn: Option<SpawnDestination>,
    pub(super) prompt_index: usize,
    pub(super) control_index: usize,
    pub(super) paused: bool,
}

// Reconstruct pending operations from the independent interpreter trace.
#[cfg(test)]
impl Pending {
    /// Reconstruct typed return slots from a comparison stack destination.
    pub(super) fn restore_destination(&mut self, next: Phase) {
        use Phase::*;
        let slot = match next {
            ScoreWait | ScoreDemoWait | KeyWait | KeyDemoWait => &mut self.menu,
            ScoreDemo | KeyDemo => {
                self.demo = if next == ScoreDemo {
                    DemoScreen::Scores
                } else {
                    DemoScreen::Keys
                };
                return;
            }
            ClearEscape | EndDemo => {
                assert!(self.spawn.is_none());
                self.spawn = Some(if next == ClearEscape {
                    SpawnDestination::Play
                } else {
                    SpawnDestination::Demo
                });
                return;
            }
            SaveUp | SaveDown | SaveLeft | SaveRight | SaveJump => {
                self.prompt_index = match next {
                    SaveUp => 0,
                    SaveDown => 1,
                    SaveLeft => 2,
                    SaveRight => 3,
                    _ => 4,
                };
                return;
            }
            ReadLeft | ReadDown | ReadUp | ReadJump | EndControls => {
                self.control_index = match next {
                    ReadLeft => 0,
                    ReadDown => 1,
                    ReadUp => 2,
                    ReadJump => 3,
                    _ => 4,
                };
                return;
            }
            CheckUnpause => {
                self.paused = true;
                return;
            }
            Attract | ChoosePlayers | AnnouncePlayer | Move | PlayFootstep | UpdateActors
            | CheckDeath | LoseLife | ShowRanking | StartDelay | RestartTitle | KeyInstructions => {
                return;
            }
            TestReturn => return,
            _ => &mut self.host,
        };
        debug_assert!(slot.is_none(), "already waiting for {slot:?}");
        *slot = Some(next);
    }
}
