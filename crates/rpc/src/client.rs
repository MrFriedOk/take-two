use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity::ActivityType};

const CLIENT_ID: &str = "1588693282245050420";
const TYPE: ActivityType = ActivityType::Listening;

pub struct RpcStats<'a> {
    client: DiscordIpcClient,
    activity: Activity,
    low_activity: discord_rich_presence::activity::Activity<'a>,
}

pub struct Activity {
    song: String,
}

impl<'a> RpcStats<'a> {
    pub fn new(payload: Activity) -> Result<Self, Box<dyn std::error::Error>> {
        let mut client = DiscordIpcClient::new(CLIENT_ID);
        client.connect()?;

        let low_activity = discord_rich_presence::activity::Activity::new()
            .activity_type(TYPE)
            .name("h")
            .details("hi");

        client.set_activity(low_activity)?;

        let activity = Activity {
            song: String::new(),
        };

        Ok(Self {
            client,
            activity,
            low_activity,
        })
    }
}
