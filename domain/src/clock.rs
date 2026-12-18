use jiff::{Timestamp, ZonedDateTime, civil, tz::TimeZone};

pub trait Clock: Sync + Send {
    //TODO définir les fonctions nécessaires
    fn now(&self) -> Timestamp;
    fn time_zone(&self) -> TimeZone;
    fn now_zoned(&self) -> ZonedDateTime {
        self.now().to_zoned_datetime(self.time_zone())
    }
    fn now_local(&self) -> civil::DateTime {
        self.now_zoned().datetime()
    }
}
