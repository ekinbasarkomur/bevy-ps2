//! One save on its way to the card, a step at a time.
//!
//! [`Job`] knows what a save takes and in which order: the card is looked at, then the
//! room, then come the folder and its icon files if they are missing, and the save
//! itself last. It never waits: each step is handed to a [`Disk`], and the next one
//! follows when that has its answer. `Saves::store` runs a job to its end on the spot; a
//! save in the background is the same job, asked once a frame.
//!
//! # Two copies
//! With `Saves::in_two_copies` a save named `x` has two files, `x` and `x.2`. Each is a
//! whole save behind a number that grows by one with every write, and a checksum. A write
//! goes to the file that does *not* hold the newest whole copy, so that one is never
//! touched; a copy counts once its checksum is right, which it only is when the last byte
//! has arrived. A game's older save, a plain file `x`, counts as older than any copy, and
//! `x` is not written before `x.2` is whole.
//!
//! A game that does not ask for copies does not have their code: a job reaches it only
//! through the function pointers of [`CopySteps`].
use crate::SaveError;
use crate::savedata::{SaveReader, SaveWriter};
use crate::saves::{CLUSTER, Card, FOLDER_ROOM, icon, icon_sys, room};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// What the second file of a save is called: the save's name and this. (No name of a
/// save has a dot.)
pub(crate) const SECOND: &str = ".2";
const COPY_TAG: [u8; 4] = *b"COPY";
/// The bytes a copy has more than what it holds: 14 of every save's head, the number and
/// the length.
const COPY_ROOM: usize = 14 + 4 + 4;

/// The file of a copy.
fn copy_file(number: u32, data: &[u8]) -> Vec<u8> {
    let mut file = SaveWriter::new(COPY_TAG, 1);
    file.u32(number).bytes(data);
    file.finish()
}

/// The number of a whole copy, and what it holds. `None` for any other file.
fn open_copy(file: &[u8]) -> Option<(u32, &[u8])> {
    let mut file = SaveReader::new(file, COPY_TAG).ok()?;
    Some((file.u32().ok()?, file.bytes().ok()?))
}

/// Which of two files holds the newest whole copy, and its number.
fn newest(numbers: [Option<u32>; 2]) -> Option<(usize, u32)> {
    match numbers {
        [Some(first), Some(second)] if second > first => Some((1, second)),
        [Some(first), _] => Some((0, first)),
        [None, second] => Some((1, second?)),
    }
}

/// The place (0 or 1) of the newest whole copy among a save's two files.
pub(crate) fn newest_file(files: &[Option<Vec<u8>>; 2]) -> Option<usize> {
    let number = |file: &Option<Vec<u8>>| Some(open_copy(file.as_ref()?)?.0);
    newest([number(&files[0]), number(&files[1])]).map(|(at, _)| at)
}

/// The save in its two files: the newest whole copy, or the plain file of a game that did
/// not make copies yet.
pub(crate) fn from_copies(files: [Option<Vec<u8>>; 2]) -> Result<Vec<u8>, SaveError> {
    if let Some(at) = newest_file(&files) {
        let copy = files[at].as_deref().and_then(open_copy);
        return copy.map(|(_, data)| data.into()).ok_or(SaveError::Damaged);
    }
    match files {
        // A copy that is not whole, with nothing to fall back on.
        [Some(first), _] if first.starts_with(&COPY_TAG) => Err(SaveError::Damaged),
        [Some(first), _] => Ok(first),
        [None, Some(_)] => Err(SaveError::Damaged),
        [None, None] => Err(SaveError::NotFound),
    }
}

/// One step of a job, for a [`Disk`] to do.
pub(crate) enum Step<'a> {
    /// How the card is: see [`Disk::card`].
    Card,
    /// A file's size; negative if there is none.
    Size(&'a str),
    /// Creates a folder; negative if that did not work (on a card also if it is there).
    MakeDir(&'a str),
    /// Creates or replaces a file; negative if that did not work.
    Write(&'a str, &'a [u8]),
}

/// Does the steps, one at a time.
pub(crate) trait Disk: 'static {
    /// Whether this is a memory card, whose folders have icon files for the console's
    /// browser.
    const CARD: bool;
    /// Starts a step.
    ///
    /// # Safety
    /// What a [`Step::Write`] writes must stay where it is until [`Disk::poll`] has
    /// given the answer.
    unsafe fn begin(&mut self, step: Step);
    /// Starts reading a file, as a step of its own; the answer is negative if there is
    /// none. (Not a [`Step`]: only copies need it, and only they should have its code.)
    fn begin_read(&mut self, path: &str);
    /// The answer of the step under way, or `None` while it is still being done.
    fn poll(&mut self) -> Option<i32>;
    /// What the last [`Disk::begin_read`] read.
    fn take_read(&mut self) -> Vec<u8>;
    /// What the answer of a [`Step::Card`] says.
    fn card(&self, answer: i32) -> Card;
}

/// The step whose answer a job waits for.
#[derive(Clone, Copy)]
enum At {
    /// Nothing has been started.
    Start,
    Card,
    IconSize,
    /// The save's two files are read, for their numbers.
    First,
    Second,
    OldSize,
    Folder,
    Icon,
    IconSys,
    Data,
    /// The card is asked again, for the reason why a write failed.
    Why,
}

/// What a job does more for a save in two copies.
pub(crate) struct CopySteps<D: Disk> {
    /// Begins to read the save's two files.
    look: fn(&mut Job<D>, &mut D),
    /// One of them has been read. True once both have, and [`Job::second`] is set.
    read: fn(&mut Job<D>, &mut D, i32) -> bool,
    /// The file to write.
    file: fn(&Job<D>) -> Vec<u8>,
}

impl<D: Disk> CopySteps<D> {
    pub const ALL: &'static CopySteps<D> = &CopySteps {
        look: |job, disk| {
            job.at = At::First;
            disk.begin_read(&job.path(&job.name));
        },
        read: |job, disk, answer| {
            let file = disk.take_read();
            let number = if answer < 0 { None } else { open_copy(&file) };
            let number = number.map(|(number, _)| number);
            if let At::First = job.at {
                job.numbers[0] = number;
                job.at = At::Second;
                job.second = true;
                disk.begin_read(&job.target());
                return false;
            }
            job.numbers[1] = number;
            // Never the file of the newest whole copy; and with none, not the first: it
            // may be a save from before there were copies.
            job.second = !matches!(newest(job.numbers), Some((1, _)));
            true
        },
        file: |job| {
            let number = newest(job.numbers).map_or(0, |(_, number)| number);
            copy_file(number.wrapping_add(1), &job.data)
        },
    };
}

/// A save on its way.
pub(crate) struct Job<D: Disk> {
    pub id: u32,
    pub name: String,
    /// Whether the end of it is told as a `SaveWritten` message.
    pub told: bool,
    folder: String,
    title: String,
    data: Vec<u8>,
    /// A file made for the card, while it is written: an icon file, or a copy.
    made: Vec<u8>,
    /// The steps for two copies, if the save is kept so, the numbers of those that are
    /// there and whole, and where this one goes.
    copies: Option<&'static CopySteps<D>>,
    numbers: [Option<u32>; 2],
    second: bool,
    /// The folder and its icon files are known to be there.
    pub prepared: bool,
    /// A card state to believe instead of asking; see `Saves::pretend_card`.
    pretend: Option<Card>,
    at: At,
    needed: u32,
    free: u32,
    icons_due: bool,
}

impl<D: Disk> Job<D> {
    pub fn new(
        (id, name, told): (u32, &str, bool),
        (folder, title, prepared, copies): (&str, &str, bool, Option<&'static CopySteps<D>>),
        pretend: Option<Card>,
        data: Vec<u8>,
    ) -> Job<D> {
        Job {
            id,
            name: name.into(),
            told,
            folder: folder.into(),
            title: title.into(),
            data,
            made: Vec::new(),
            copies,
            numbers: [None; 2],
            second: false,
            prepared,
            pretend,
            at: At::Start,
            needed: 0,
            free: 0,
            icons_due: false,
        }
    }

    /// What the save holds.
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Whether nothing has been done for it yet.
    pub fn waiting(&self) -> bool {
        matches!(self.at, At::Start)
    }

    /// Other bytes for a job that has not begun.
    pub fn replace(&mut self, data: Vec<u8>) {
        debug_assert!(self.waiting());
        self.data = data;
    }

    fn path(&self, name: &str) -> String {
        format!("{}/{name}", self.folder)
    }

    /// The file this save goes to.
    fn target(&self) -> String {
        let ending = if self.second { SECOND } else { "" };
        format!("{}/{}{ending}", self.folder, self.name)
    }

    /// Goes on as far as the disk has come. The result once the save is written, or
    /// could not be.
    pub fn poll(&mut self, disk: &mut D) -> Option<Result<(), SaveError>> {
        if self.waiting()
            && let Some(result) = self.ask(disk, At::Card)
        {
            return Some(result);
        }
        loop {
            let answer = disk.poll()?;
            if let Some(result) = self.answered(disk, answer) {
                return Some(result);
            }
        }
    }

    /// Asks how the card is, on the way in or after a failure.
    fn ask(&mut self, disk: &mut D, at: At) -> Option<Result<(), SaveError>> {
        self.at = at;
        if let Some(card) = self.pretend {
            return self.looked(disk, card);
        }
        unsafe { disk.begin(Step::Card) };
        None
    }

    /// The card's state is known.
    fn looked(&mut self, disk: &mut D, card: Card) -> Option<Result<(), SaveError>> {
        if let At::Why = self.at {
            // The card looked fine beforehand, and the write did not work.
            return Some(Err(match card {
                Card::Ready(_) if D::CARD => SaveError::CardFull,
                Card::Unformatted => SaveError::NotFormatted,
                _ => SaveError::NoCard,
            }));
        }
        self.free = match card {
            Card::Missing => return Some(Err(SaveError::NoCard)),
            Card::Unformatted => return Some(Err(SaveError::NotFormatted)),
            Card::Ready(free) => free,
            // No answer that makes sense: writing is tried anyway.
            Card::Unknown => u32::MAX,
        };
        // The data, and a little for its entry in the folder.
        let more = if self.copies.is_some() { COPY_ROOM } else { 0 };
        self.needed = room(self.data.len() + more) + CLUSTER;
        // The icon files are for the console's browser, which only a memory card has.
        // They are written only if they are missing: they never change.
        if D::CARD && !self.prepared {
            self.at = At::IconSize;
            unsafe { disk.begin(Step::Size(&self.path("icon.sys"))) };
            return None;
        }
        self.look_at_copies(disk)
    }

    fn look_at_copies(&mut self, disk: &mut D) -> Option<Result<(), SaveError>> {
        let Some(copies) = self.copies else {
            return self.look_at_room(disk);
        };
        (copies.look)(self, disk);
        None
    }

    fn look_at_room(&mut self, disk: &mut D) -> Option<Result<(), SaveError>> {
        if self.needed > self.free {
            // A save that is replaced gives its room back first.
            self.at = At::OldSize;
            unsafe { disk.begin(Step::Size(&self.target())) };
        } else {
            self.make_folder(disk);
        }
        None
    }

    fn make_folder(&mut self, disk: &mut D) {
        if self.prepared {
            self.write_data(disk);
        } else {
            self.at = At::Folder;
            unsafe { disk.begin(Step::MakeDir(&self.folder)) };
        }
    }

    fn write_icon(&mut self, disk: &mut D, at: At, name: &str, bytes: Vec<u8>) {
        self.at = at;
        self.made = bytes;
        // (Kept in the job until the next step.)
        unsafe { disk.begin(Step::Write(&self.path(name), &self.made)) };
    }

    fn write_data(&mut self, disk: &mut D) {
        self.at = At::Data;
        let file = match self.copies {
            Some(copies) => {
                self.made = (copies.file)(self);
                &self.made
            }
            None => &self.data,
        };
        // (Kept in the job, which is there until this is done: see `Writer`.)
        unsafe { disk.begin(Step::Write(&self.target(), file)) };
    }

    /// The step under way has its answer: on to the next one.
    fn answered(&mut self, disk: &mut D, answer: i32) -> Option<Result<(), SaveError>> {
        let failed = answer < 0;
        match self.at {
            At::Start => {}
            At::Card | At::Why => {
                let card = disk.card(answer);
                return self.looked(disk, card);
            }
            At::IconSize => {
                if failed {
                    self.icons_due = true;
                    self.needed += FOLDER_ROOM;
                }
                return self.look_at_copies(disk);
            }
            At::First | At::Second => {
                if let Some(copies) = self.copies
                    && (copies.read)(self, disk, answer)
                {
                    return self.look_at_room(disk);
                }
            }
            At::OldSize => {
                let back = if failed {
                    0
                } else {
                    room(answer as usize) + CLUSTER
                };
                if self.needed > self.free.saturating_add(back) {
                    return Some(Err(SaveError::CardFull));
                }
                self.make_folder(disk);
            }
            // (A card reports a folder that is there already as a failure like any
            // other: the first file written into it is the judge.)
            At::Folder if failed && !D::CARD => return Some(Err(SaveError::NoCard)),
            At::Folder if self.icons_due => {
                self.write_icon(disk, At::Icon, "icon.icn", icon());
            }
            At::Icon | At::IconSys | At::Data if failed => {
                // A browser refuses a write when the site's storage is full.
                if cfg!(target_arch = "wasm32") {
                    return Some(Err(SaveError::CardFull));
                }
                return self.ask(disk, At::Why);
            }
            At::Icon => {
                let bytes = icon_sys(&self.title);
                self.write_icon(disk, At::IconSys, "icon.sys", bytes);
            }
            At::Folder | At::IconSys => {
                self.prepared = true;
                self.write_data(disk);
            }
            At::Data => return Some(Ok(())),
        }
        None
    }
}

/// The saves on their way, the one being written first, and the results nobody has
/// taken yet.
#[derive(Default)]
pub(crate) struct Writer<D: Disk> {
    pub disk: D,
    pub jobs: Vec<Job<D>>,
    pub ended: Vec<Ended>,
    pub last_id: u32,
}

/// How a save went.
pub(crate) struct Ended {
    pub id: u32,
    pub name: String,
    pub told: bool,
    pub result: Result<(), SaveError>,
}

impl<D: Disk> Writer<D> {
    /// Lines a save up. One of the same name that has not begun is replaced: its place
    /// in the line, and its id, stay. (Not one whose result somebody waits for by its
    /// id: two would wait for the same one.)
    pub fn add(&mut self, mut job: Job<D>) -> u32 {
        let same = |other: &&mut Job<D>| {
            other.waiting() && other.told && job.told && other.name == job.name
        };
        if let Some(other) = self.jobs.iter_mut().rev().find(same) {
            other.replace(core::mem::take(&mut job.data));
            return other.id;
        }
        self.last_id = self.last_id.wrapping_add(1);
        job.id = self.last_id;
        self.jobs.push(job);
        self.last_id
    }

    /// Goes on as far as the disk has come, without waiting. True once a job has ended
    /// with the folder and its icon files in place.
    pub fn poll(&mut self) -> bool {
        let mut prepared = false;
        while let Some(job) = self.jobs.first_mut() {
            job.prepared |= prepared;
            let Some(result) = job.poll(&mut self.disk) else {
                break;
            };
            let job = self.jobs.remove(0);
            prepared |= job.prepared;
            self.ended.push(Ended {
                id: job.id,
                name: job.name.clone(),
                told: job.told,
                result,
            });
        }
        prepared
    }

    /// Takes the result of one save.
    pub fn take(&mut self, id: u32) -> Option<Result<(), SaveError>> {
        let at = self.ended.iter().position(|ended| ended.id == id)?;
        Some(self.ended.remove(at).result)
    }

    /// The bytes on their way for `name`: the newest ones.
    pub fn on_the_way(&self, name: &str) -> Option<&[u8]> {
        let job = self.jobs.iter().rev().find(|job| job.name == name)?;
        Some(job.data())
    }
}

impl<D: Disk> Drop for Writer<D> {
    /// The disk reads from the job at work: it ends before the job goes.
    fn drop(&mut self) {
        while self.jobs.first().is_some_and(|job| !job.waiting()) {
            self.poll();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    /// A card that takes three questions for every step, with files that can be looked
    /// at, and a step that fails.
    #[derive(Default)]
    struct SlowCard {
        files: Vec<(String, Vec<u8>)>,
        log: Vec<String>,
        busy: u32,
        answer: i32,
        free: u32,
        fails: Option<&'static str>,
        read: Vec<u8>,
        /// The power goes off in this step (counted from 0); a write gets as many bytes
        /// onto the card as the second number says.
        cut: Option<(usize, usize)>,
        off: bool,
    }

    impl Disk for SlowCard {
        const CARD: bool = true;

        unsafe fn begin(&mut self, step: Step) {
            assert_eq!(self.busy, 0, "one step at a time");
            self.busy = 3;
            let size = |path: &str| self.files.iter().find(|(name, _)| name == path);
            let (line, answer) = match &step {
                Step::Card => ("card".to_string(), 0),
                Step::Size(path) => (
                    format!("size {path}"),
                    size(path).map_or(-4, |(_, data)| data.len() as i32),
                ),
                Step::MakeDir(path) => (format!("folder {path}"), -4),
                Step::Write(path, data) => (format!("write {path} {}", data.len()), 0),
            };
            let fails = self.fails.is_some_and(|what| line.starts_with(what));
            self.answer = if fails { -3 } else { answer };
            if let (Step::Write(path, data), false) = (step, fails) {
                self.files.retain(|(name, _)| name != path);
                let whole = data.len();
                let arrived = match self.cut {
                    Some((step, bytes)) if step == self.log.len() => bytes.min(whole),
                    _ => whole,
                };
                self.files.push((path.into(), data[..arrived].into()));
            }
            self.off |= self.cut.is_some_and(|(step, _)| step == self.log.len());
            self.log.push(line);
        }

        fn begin_read(&mut self, path: &str) {
            // Like the question for its size, with the bytes.
            unsafe { self.begin(Step::Size(path)) };
            if let Some(line) = self.log.last_mut() {
                *line = format!("read {path}");
            }
            let file = self.files.iter().find(|(name, _)| name == path);
            self.read = file.map(|(_, data)| data.clone()).unwrap_or_default();
        }

        fn poll(&mut self) -> Option<i32> {
            if self.off {
                return None;
            }
            self.busy = self.busy.saturating_sub(1);
            (self.busy == 0).then_some(self.answer)
        }

        fn take_read(&mut self) -> Vec<u8> {
            core::mem::take(&mut self.read)
        }

        fn card(&self, _: i32) -> Card {
            Card::Ready(self.free)
        }
    }

    fn job(name: &str, data: &[u8]) -> Job<SlowCard> {
        Job::new(
            (0, name, true),
            ("F", "Title", false, None),
            None,
            data.into(),
        )
    }

    fn writer(free: u32) -> Writer<SlowCard> {
        Writer {
            disk: SlowCard {
                free,
                ..Default::default()
            },
            jobs: Vec::new(),
            ended: Vec::new(),
            last_id: 0,
        }
    }

    /// Asks once a frame until everything is written; the frames that took.
    fn run(writer: &mut Writer<SlowCard>) -> u32 {
        let mut frames = 0;
        while !writer.jobs.is_empty() {
            writer.poll();
            frames += 1;
            assert!(frames < 1000);
        }
        frames
    }

    #[test]
    fn a_first_save_makes_the_folder_and_its_icon_before_the_data() {
        let mut writer = writer(1 << 20);
        let id = writer.add(job("a", &[1, 2, 3]));
        assert!(run(&mut writer) > 5, "it takes its time");
        assert_eq!(
            writer.disk.log,
            [
                "card",
                "size F/icon.sys",
                "folder F",
                "write F/icon.icn 640",
                "write F/icon.sys 964",
                "write F/a 3"
            ]
        );
        assert_eq!(writer.take(id), Some(Ok(())));
        assert_eq!(writer.take(id), None);
    }

    #[test]
    fn saves_are_written_in_order_and_a_waiting_one_is_replaced() {
        let mut writer = writer(1 << 20);
        writer.disk.files.push(("F/icon.sys".into(), Vec::new()));
        let first = writer.add(job("a", &[1]));
        writer.poll();
        // The first has begun: another of its name comes after it. The third replaces
        // the second, which has not begun.
        let second = writer.add(job("a", &[2, 2]));
        let third = writer.add(job("a", &[3, 3, 3]));
        assert!(first != second && second == third);
        assert_eq!(writer.on_the_way("a"), Some(&[3u8, 3, 3][..]));
        assert_eq!(writer.on_the_way("b"), None);
        run(&mut writer);
        let log = writer.disk.log.iter();
        let writes: Vec<_> = log.filter(|l| l.starts_with("write")).collect();
        assert_eq!(writes, ["write F/a 1", "write F/a 3"]);
        assert_eq!(writer.ended.len(), 2);
        // The folder was looked at once: the second job knew about it.
        let looks = writer.disk.log.iter().filter(|l| l.starts_with("size"));
        assert_eq!(looks.count(), 1);
    }

    #[test]
    fn a_full_card_is_refused_before_anything_is_written() {
        let mut writer = writer(2048);
        writer.disk.files.push(("F/icon.sys".into(), Vec::new()));
        let id = writer.add(job("a", &[0; 2000]));
        run(&mut writer);
        assert_eq!(writer.take(id), Some(Err(SaveError::CardFull)));
        assert_eq!(writer.disk.log, ["card", "size F/icon.sys", "size F/a"]);
        // The same save fits where it replaces one of its size.
        writer.disk.files.push(("F/a".into(), [1; 2000].into()));
        let id = writer.add(job("a", &[0; 2000]));
        run(&mut writer);
        assert_eq!(writer.take(id), Some(Ok(())));
    }

    #[test]
    fn a_failed_write_asks_the_card_why_and_the_next_save_goes_on() {
        let mut writer = writer(1 << 20);
        writer.disk.files.push(("F/icon.sys".into(), Vec::new()));
        writer.disk.fails = Some("write F/a");
        let a = writer.add(job("a", &[1]));
        let b = writer.add(job("b", &[2]));
        run(&mut writer);
        assert_eq!(writer.take(a), Some(Err(SaveError::CardFull)));
        assert_eq!(writer.take(b), Some(Ok(())));
    }

    fn copy(data: &[u8]) -> Job<SlowCard> {
        Job::new(
            (0, "a", false),
            ("F", "Title", false, Some(CopySteps::ALL)),
            None,
            data.into(),
        )
    }

    type Files = Vec<(String, Vec<u8>)>;

    fn load(files: &Files) -> Result<Vec<u8>, SaveError> {
        let read = |path| files.iter().find(|(name, _)| name == path);
        from_copies(["F/a", "F/a.2"].map(|path| Some(read(path)?.1.clone())))
    }

    /// Stores `data` on a card with these files; what is on it after, and the steps.
    /// With `cut` the power goes off on the way.
    fn store(files: &Files, data: &[u8], cut: Option<(usize, usize)>) -> (Files, usize) {
        let mut writer = writer(1 << 20);
        writer.disk.files = files.clone();
        writer.disk.cut = cut;
        writer.add(copy(data));
        for _ in 0..200 {
            writer.poll();
        }
        assert_eq!(writer.jobs.is_empty(), cut.is_none());
        let left = (writer.disk.files.clone(), writer.disk.log.len());
        writer.disk.off = false; // lets the writer end
        left
    }

    #[test]
    fn whenever_the_power_goes_the_old_save_or_the_new_one_loads() {
        let icon: (String, Vec<u8>) = ("F/icon.sys".into(), Vec::new());
        let old = b"the old save, which is longer than the new one".to_vec();
        let new = b"the new save".to_vec();
        // What may be on the card before: a plain save of an older version of the game,
        // one copy, and two of them with either the newest.
        let plain = [icon, ("F/a".into(), old.clone())].to_vec();
        let one = [plain[0].clone()].to_vec();
        let one = store(&one, &old, None).0;
        let two = store(&store(&one, b"?", None).0, &old, None).0;
        let three = store(&two, &old, None).0;
        for before in [plain, one, two, three] {
            assert_eq!(load(&before).as_ref(), Ok(&old));
            let (after, steps) = store(&before, &new, None);
            assert_eq!(load(&after).as_ref(), Ok(&new));
            // The last step is the write. Whole on the card is written, even if the
            // game was never told.
            let whole = new.len() + COPY_ROOM;
            for step in 0..steps {
                for bytes in 0..=whole {
                    let torn = store(&before, &new, Some((step, bytes))).0;
                    let written = step == steps - 1 && bytes == whole;
                    let expected = if written { &new } else { &old };
                    assert_eq!(load(&torn).as_ref(), Ok(expected), "{step} {bytes}");
                    // And the next save works as if nothing had been.
                    let next = store(&torn, b"next", None).0;
                    assert_eq!(load(&next).as_deref(), Ok(&b"next"[..]));
                }
            }
        }
    }

    #[test]
    fn a_first_copy_that_is_torn_is_damaged_and_none_is_not_found() {
        assert_eq!(load(&Vec::new()), Err(SaveError::NotFound));
        let steps = store(&Vec::new(), b"new", None).1;
        let torn = store(&Vec::new(), b"new", Some((steps - 1, 5))).0;
        assert_eq!(load(&torn), Err(SaveError::Damaged));
    }

    #[test]
    fn a_save_that_has_begun_is_ended_when_the_writer_goes() {
        let mut writer = writer(1 << 20);
        writer.add(job("a", &[1]));
        writer.poll();
        drop(writer); // `SlowCard` panics if a step is begun during another
    }
}
