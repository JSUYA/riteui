//! Home updates return complete snapshots. The assistant can propose a command.
use crate::model::*;

pub trait HomeApi {
    fn snapshot(&self) -> Home;
    fn register(
        &self,
        current: &Home,
        kind: Kind,
        room: Room,
        name: &str,
    ) -> Result<(Home, Id), String>;
    fn execute(&self, current: &Home, command: Command) -> Result<Home, String>;
}

pub trait AssistantApi {
    fn reply(&self, home: &Home, transcript: &str) -> (String, Option<Command>);
}

pub trait VoiceApi {
    fn recognize(&self) -> String;
    fn speak(&self, text: &str) -> Result<(), String>;
}

pub struct Services {
    pub home: Box<dyn HomeApi>,
    pub assistant: Box<dyn AssistantApi>,
    pub voice: Box<dyn VoiceApi>,
}
