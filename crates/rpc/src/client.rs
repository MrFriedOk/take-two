use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity::ActivityType};

const CLIENT_ID: &str = "1588693282245050420";
const TYPE: ActivityType = ActivityType::Listening;

pub struct RpcStats {
    client: DiscordIpcClient,
    activity: Activity,
}

pub struct Activity {
    song: String,
}

impl RpcStats {
    pub fn new(payload: Activity) -> Result<Self, Box<dyn std::error::Error>> {
        let mut client = DiscordIpcClient::new(CLIENT_ID);
        client.connect()?;

        let activity = discord_rich_presence::activity::Activity::new()
            .activity_type(TYPE)
            .name("h")
            .details("hi");

        client.set_activity(activity)?;

        let activity = Activity {
            song: String::new(),
        };

        Ok(Self { client, activity })
    }
}
