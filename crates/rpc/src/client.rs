use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{self, ActivityType, Party},
};

const CLIENT_ID: &str = "1588693282245050420";
const TYPE: ActivityType = ActivityType::Listening;
const CLIENT_NAME: &str = "take-two";

pub struct RpcStats {
    open: bool,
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
    pub fn new(activity: Option<Activity>) -> Result<Self, Box<dyn std::error::Error>> {
        let mut client = DiscordIpcClient::new(CLIENT_ID);
        client.connect()?;
        let open = true;

        let mut song = String::new();
        let mut album = String::new();
        let mut artist = String::new();

        if let Some(activity) = activity {
            song.push_str(&*activity.song.unwrap_or(String::from("unkown song")));
            album.push_str(&*activity.album.unwrap_or(String::from("unkown album")));
            artist.push_str(&*activity.artist.unwrap_or(String::from("unkown artist")));
        }

        let low_activity = discord_rich_presence::activity::Activity::new()
            .activity_type(TYPE)
            .name(song)
            .state(artist)
            .party(Party::new().id(album));

        client.set_activity(low_activity)?;

        Ok(Self { open, client })
    }

    pub fn update(&mut self, payload: Activity) -> Result<(), Box<dyn std::error::Error>> {
        self.client.clear_activity();

        let song = payload.song.unwrap_or_default();
        let album = payload.album.unwrap_or_default();
        let artist = payload.artist.unwrap_or_default();

        let activity = discord_rich_presence::activity::Activity::new()
            .activity_type(TYPE)
            .name(song)
            .state(album)
            .state(artist);

        self.client.set_activity(activity)?;

        Ok(())
    }

    pub fn close(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.client.close()?;
        self.open = false;
        Ok(())
    }

    pub fn reconnect(
        &mut self,
        activity: Option<Activity>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.client.reconnect()?;
        self.open = true;
        Ok(())
    }
}
