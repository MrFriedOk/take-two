use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{self, ActivityType},
};

const CLIENT_ID: &str = "1588693282245050420";
const TYPE: ActivityType = ActivityType::Listening;
const CLIENT_NAME: &str = "take-two";

pub struct RpcStats {
    client: DiscordIpcClient,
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
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut client = DiscordIpcClient::new(CLIENT_ID);
        client.connect()?;

        let low_activity = discord_rich_presence::activity::Activity::new()
            .activity_type(TYPE)
            .name(CLIENT_NAME);

        client.set_activity(low_activity)?;

        Ok(Self { client })
    }

    pub fn update(&mut self, payload: Activity) -> Result<(), Box<dyn std::error::Error>> {
        let (song, album, artist) = match (payload.song, payload.album, payload.artist) {
            (song, album, payload) => {
                match song {
                    Some
                }
            }
        };
        let activity = discord_rich_presence::activity::Activity::new()
            .name(CLIENT_NAME)
            .activity_type(TYPE);

        self.client.set_activity(activity)?;
        Ok(())
    }

    pub fn close(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.client.close()?;
        Ok(())
    }

    pub fn reconnect(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.client.reconnect()?;
        Ok(())
    }
}
