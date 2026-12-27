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
include!("phase_trace.rs");

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum DemoScreen {
    #[default]
    Scores,
    Keys,
}

impl DemoScreen {
    pub(super) fn resume(self) -> Phase {
        match self {
            Self::Scores => Phase::ScoreDemo,
            Self::Keys => Phase::KeyDemo,
        }
    }
}

// Only operations with multiple possible destinations need runtime state.
// Each can be pending at most once, even when a demo pauses for sound or input.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Pending {
    pub(super) host: Option<Phase>,
    pub(super) menu: Option<Phase>,
    pub(super) demo: DemoScreen,
    pub(super) spawn: Option<Phase>,
    pub(super) prompt_index: usize,
    pub(super) control_index: usize,
    pub(super) paused: bool,
}

// Reconstruct pending operations from the independent interpreter trace.
#[cfg(test)]
impl Pending {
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
            ClearEscape | EndDemo => &mut self.spawn,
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
