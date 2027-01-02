use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity::ActivityType};

const CLIENT_ID: &str = "1588693282245050420";
const TYPE: ActivityType = ActivityType::Listening;
const CLIENT_NAME: &str = "take-two";

pub struct RpcStats {
    client: DiscordIpcClient,
    activity: Activity,
}

pub struct Activity {
    pub song: Option<String>,
    pub album: Option<String>,
    pub artist: Option<String>,
}

impl Activity {
    pub fn empty() -> Self {
        Self {
            song: None,
            album: None,
            artist: None,
        }
    }
}

impl RpcStats {
    pub fn new(payload: Option<Activity>) -> Result<Self, Box<dyn std::error::Error>> {
        let mut client = DiscordIpcClient::new(CLIENT_ID);
        client.connect()?;

        let low_activity = discord_rich_presence::activity::Activity::new()
            .activity_type(TYPE)
            .name(CLIENT_NAME)
            .details("d\ns");

        client.set_activity(low_activity)?;

        let activity = match payload {
            Some(activity) => activity,
            None => Activity::empty(),
        };

        Ok(Self { client, activity })
    }
}
