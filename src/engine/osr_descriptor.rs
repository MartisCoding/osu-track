use std::io::Read;

use log::{debug, error, info, trace};

/// Convenience function to parse an osu! replay file.
/// Checks file existence and extension
/// Returns a Replay object.
pub fn parse_osr(file: &str) -> Result<Replay, std::io::Error> {
    // Make sure the file exists and has correct extension
    let path = std::path::Path::new(file);
    if !path.exists() {
        error!("File not found: {}", file);
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "File not found"));
    }
    if path.extension().map(|e| e != "osr").unwrap_or(true) {
        error!("Invalid file extension, expected '.osr', received: {}", file);
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "Invalid file extension"));
    }
    Replay::from_osr_file(file)
}


/// The exact representation of .osr file according to https://osu.ppy.sh/wiki/en/Client/File_formats/osr_%28file_format%29
pub struct Replay {
    /// Game mode of replay (0 = osu!, 1 = osu!taiko, 2 = osu!catch, 3 = osu!mania)
    /// 
    /// Note: only osu! mode will be fully supported for a working prototype.
    pub gamemode: u8,
    
    /// Version of the game when replay was created (e.g. 20131216)
    pub version: u32,
    
    /// MD5 hash of the beatmap
    pub beatmap_hash: String,
    
    /// Name of the player
    pub player_name: String,
    
    /// MD5 hash of the replay data
    pub replay_hash: String,
    
    /// Number of 300s in the replay ("great" in osu!Lazer)
    pub greats: u16,
    
    /// Number of 100s in the replay ("ok" in osu!Lazer)
    pub oks: u16,
    
    /// Number of 50s in the replay ("meh" in osu!Lazer)
    pub mehs: u16,
    
    /// Number of Gekis in osu!, Max 300s in osu!mania (not supported)
    pub _gekis: u16,
    
    /// Number of Katus in osu!, 200s in osu!mania (not supported)
    pub _katus: u16,
    
    /// Number of misses in the replay
    pub misses: u16,
    
    /// Total score displayed on the score report
    pub total_score: u32,

    /// Greatest combo displayed on the score report
    pub max_combo: u16,

    /// Perfect / full combo (1 = no misses and no slider breaks and no early finished sliders)
    pub perfect_or_full_combo: u8,

    /// Mods used. (TODO: paste mod reference here)
    pub mods: u32,

    /// Life bar graph (string for now, according to reference it is string in the file, but i will think of a better representation later)
    pub life_bar_graph: String,

    /// Time stamp (reference actually references to a so called Windows ticks in C# or DateTime.Ticks, need to implement conversion)
    pub timestamp: u64,

    /// Length in bytes of compressed replay data
    pub compressed_data_length: u32,

    /// Compressed replay data as byte array, according to reference it is compressed using LZMA, so it needs to be decompressed.
    /// Currently data is represented as a timeline SoA of (time_delta, x_coord, y_coord, action_combination).
    pub compressed_data: Timeline,

    /// Online score ID
    pub online_score_id: u64,

    /// Additional mod information. Only present if Target Practise is enabled. 
    /// Whatever this is... It is according to reference double. 
    /// I don't about why it is a double.
    pub additional_mod_info: f64,
}

impl Replay {
    pub const fn new() -> Self {
        Replay {
            gamemode: 0,
            version: 0,
            beatmap_hash: String::new(),
            player_name: String::new(),
            replay_hash: String::new(),
            greats: 0,
            oks: 0,
            mehs: 0,
            _gekis: 0,
            _katus: 0,
            misses: 0,
            total_score: 0,
            max_combo: 0,
            perfect_or_full_combo: 0,
            mods: 0,
            life_bar_graph: String::new(),
            timestamp: 0,
            compressed_data_length: 0,
            compressed_data: Timeline::new(),
            online_score_id: 0,
            additional_mod_info: 0.0,
        }
    }

    pub fn from_osr_file(path: &str) -> Result<Self, std::io::Error> {
        let mut replay = Self::new();
        
        info!("Loading replay from .osr file: {}", path);
        let file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(_) => {
                error!("Failed to open .osr file");
                return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "File not found"));
            },
        };
        let mut reader = std::io::BufReader::new(file);

        info!("Reading replay data...");
        debug!("Reading gamemode...");
        replay.gamemode = read_osr_byte(&mut reader)?;
        trace!("Gamemode: {}", replay.gamemode);

        debug!("Reading version...");
        replay.version = read_osr_integer(&mut reader)?;
        trace!("Version: {}", replay.version);

        debug!("Reading beatmap hash...");
        replay.beatmap_hash = read_osr_string(&mut reader)?.unwrap_or_default();
        trace!("Beatmap Hash: {}", replay.beatmap_hash);

        debug!("Reading player name...");
        replay.player_name = read_osr_string(&mut reader)?.unwrap_or_default();
        trace!("Player Name: {}", replay.player_name);

        debug!("Reading replay hash...");
        replay.replay_hash = read_osr_string(&mut reader)?.unwrap_or_default();
        trace!("Replay Hash: {}", replay.replay_hash);

        debug!("Reading GREATs");
        replay.greats = read_osr_short(&mut reader)?;
        trace!("Greats: {}", replay.greats);

        debug!("Reading OKs...");
        replay.oks = read_osr_short(&mut reader)?;
        trace!("OKs: {}", replay.oks);

        debug!("Reading MEHs...");
        replay.mehs = read_osr_short(&mut reader)?;
        trace!("MEHs: {}", replay.mehs);

        debug!("Reading GEKIs...");
        replay._gekis = read_osr_short(&mut reader)?;
        trace!("GEKIs: {}", replay._gekis);

        debug!("Reading KATUs...");
        replay._katus = read_osr_short(&mut reader)?;
        trace!("KATUs: {}", replay._katus);

        debug!("Reading misses...");
        replay.misses = read_osr_short(&mut reader)?;
        trace!("Misses: {}", replay.misses);

        debug!("Reading total score...");
        replay.total_score = read_osr_integer(&mut reader)?;
        trace!("Total Score: {}", replay.total_score);

        debug!("Reading max combo...");
        replay.max_combo = read_osr_short(&mut reader)?;
        trace!("Max Combo: {}", replay.max_combo);

        debug!("Reading perfect/full combo...");
        replay.perfect_or_full_combo = read_osr_byte(&mut reader)?;
        trace!("Perfect/Full Combo: {}", replay.perfect_or_full_combo);

        debug!("Reading mods...");
        replay.mods = read_osr_integer(&mut reader)?;
        trace!("Mods: {}", replay.mods);

        debug!("Reading life bar graph...");
        replay.life_bar_graph = read_osr_string(&mut reader)?.unwrap_or_default();
        trace!("Life Bar Graph (Length): {}", replay.life_bar_graph.len());

        debug!("Reading timestamp...");
        replay.timestamp = read_osr_long(&mut reader)?;
        trace!("Timestamp: {}", replay.timestamp);

        debug!("Reading compressed data length...");
        replay.compressed_data_length = read_osr_integer(&mut reader)?;
        trace!("Compressed Data Length: {}", replay.compressed_data_length);

        debug!("Reading compressed data and decompressing into timeline object...");
        replay.compressed_data = read_compressed_replay_data(&mut reader, replay.compressed_data_length as usize)?;
        trace!("Data len: {}", replay.compressed_data.len());

        debug!("Reading online score ID...");
        replay.online_score_id = read_osr_long(&mut reader)?;
        trace!("Online Score ID: {}", replay.online_score_id);

        debug!("Reading additional mod info...");
        replay.additional_mod_info = read_osr_double(&mut reader)?;
        trace!("Additional Mod Info: {}", replay.additional_mod_info);
        Ok(replay) 
    }
}

/// ULEB128 (Unsigned Little Endian Base 128) - variable-length encoding for unsigned integers
/// used in osu! for a compact storage of integers
fn read_uleb128<R: Read>(reader: &mut R) -> Result<u64, std::io::Error> {
    let mut result = 0u64;
    let mut shift = 0;
    loop {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte)?;
        let byte_val = byte[0] as u64;
        result |= (byte_val & 0x7F) << shift;
        if byte_val & 0x80 == 0 {
            break;
        }
        shift += 7;
    }
    Ok(result)
}


/// Osu! String - special string format used in osu! files. Maybe empty (0x00 marker) or contain data (0x0b marker)
pub fn read_osr_string<R: Read>(reader: &mut R) -> Result<Option<String>, std::io::Error> {
    let mut marker = [0u8; 1];
    reader.read_exact(&mut marker)?;
    match marker[0] {
        0x0 => Ok(None),
        0x0b => {
            let length = read_uleb128(reader)? as usize;
            let mut buffer = vec![0u8; length];
            reader.read_exact(&mut buffer)?;
            let string = String::from_utf8(buffer)
                .map_err(|e| {
                    error!("Failed to read osu! string: {}", e);
                    std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid UTF-8 sequence")
                })?;
            Ok(Some(string))
        }
        _ => {
            error!("Invalid string marker: {:02x}", marker[0]);
            Err(
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData, 
                    format!("Invalid string marker: {:02x}", marker[0])
                )
            )
        }
    }
}

pub fn read_osr_byte<R: Read>(reader: &mut R) -> Result<u8, std::io::Error> {
    let mut byte = [0u8; 1];
    reader.read_exact(&mut byte)?;
    Ok(byte[0])
}

pub fn read_osr_short<R: Read>(reader: &mut R) -> Result<u16, std::io::Error> {
    let mut buffer = [0u8; 2];
    reader.read_exact(&mut buffer)?;
    Ok(u16::from_le_bytes(buffer))
}

pub fn read_osr_integer<R: Read>(reader: &mut R) -> Result<u32, std::io::Error> {
    let mut buffer = [0u8; 4];
    reader.read_exact(&mut buffer)?;
    Ok(u32::from_le_bytes(buffer))
}

pub fn read_osr_long<R: Read>(reader: &mut R) -> Result<u64, std::io::Error> {
    let mut buffer = [0u8; 8];
    reader.read_exact(&mut buffer)?;
    Ok(u64::from_le_bytes(buffer))
}

pub fn read_osr_double<R: Read>(reader: &mut R) -> Result<f64, std::io::Error> {
    let mut buffer = [0u8; 8];
    reader.read_exact(&mut buffer)?;
    Ok(f64::from_le_bytes(buffer))
}

pub fn read_compressed_replay_data<R: Read>(reader: &mut R, length: usize) -> Result<Timeline, std::io::Error> {
    let mut data = vec![0u8; length];
    reader.read_exact(&mut data)?;

    let props = data[0];
    let lc = props % 9;
    let rest = props / 9;
    let lp = rest % 5;
    let pb = rest / 5;

    let dictionary_size = u32::from_le_bytes([
        data[1], data[2], data[3], data[4]
    ]);

    let uncompressed_size = {
        let size = u64::from_le_bytes([
        data[5], data[6], data[7], data[8], 
        data[9], data[10], data[11], data[12]]);
        if size == u64::MAX {
            None
        } else {
            Some(size)
        }
    };

    let lzma_properties = lzma::Properties {
        lc: lc as u8,
        lp: lp as u8,
        pb: pb as u8,
        dictionary: dictionary_size,
        uncompressed: uncompressed_size,
    };

    let mut decompressor = match lzma::Reader::new(&data[..], lzma_properties) {
        Ok(decompressor) => decompressor,
        Err(e) => {
            error!("Failed to create LZMA decompressor: {}", e);
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Failed to create LZMA decompressor"));
        }
    };
    let mut decompressed_data = Vec::new();
    decompressor.read_to_end(&mut decompressed_data)?;
    let replay_data_string = String::from_utf8(decompressed_data)
        .map_err(|e| {
            error!("Failed to read replay data string: {}", e);
            std::io::Error::new(std::io::ErrorKind::InvalidData, "Failed to read replay data string")
        })?;
    Ok(Timeline::from_decompressed_data(&replay_data_string))
}

/// Representation of LZMA decompressed replay data.
/// 
/// Decompressed LZMA stram contains data separated by commas. Each piece, denotes an action, represented by 4 numbers in the dorm 'w | x | y |'
/// 
/// w - long. Time in milliseconds since the previous action.
/// x - float. X-coordinate of the cursor from 0 - 512.
/// y - float. Y-coordinate of the cursor from 0 - 384.
/// z - integer. Bitwise combination of keys/mouse buttons pressed (M1 = 1, M2 = 2, M3 = 4, M4 = 8, Smoke = 16) (K1 is always used with M1; K2 is always used with M2: 1 + 4 = 5; 2 + 8 = 10);
pub struct Timeline {
    pub time_deltas: Vec<u64>,
    pub x_coords: Vec<f32>,
    pub y_coords: Vec<f32>,
    pub action_combinations: Vec<u32>,
}

impl Timeline {
    pub const fn new() -> Self {
        Timeline {
            time_deltas: Vec::new(),
            x_coords: Vec::new(),
            y_coords: Vec::new(),
            action_combinations: Vec::new(),
        }
    }

    pub fn from_decompressed_data(data: &str) -> Self {
        let mut timeline = Timeline::new();
        for action in data.split(',') {
            let parts: Vec<&str> = action.split('|').collect();
            if parts.len() == 4 {
                timeline.time_deltas.push(parts[0].parse().unwrap_or(0));
                timeline.x_coords.push(parts[1].parse().unwrap_or(0.0));
                timeline.y_coords.push(parts[2].parse().unwrap_or(0.0));
                timeline.action_combinations.push(parts[3].parse().unwrap_or(0));
            }
        }
        timeline
    }

    pub fn fill(&mut self, data: &str) {
        for action in data.split(',') {
            let parts: Vec<&str> = action.split('|').collect();
            if parts.len() == 4 {
                self.time_deltas.push(parts[0].parse().unwrap_or(0));
                self.x_coords.push(parts[1].parse().unwrap_or(0.0));
                self.y_coords.push(parts[2].parse().unwrap_or(0.0));
                self.action_combinations.push(parts[3].parse().unwrap_or(0));
            }
        }
    }

    pub fn get(&self, idx: usize) -> Option<Action> {
        if idx < self.time_deltas.len() {
            Some(Action {
                time_delta: self.time_deltas[idx],
                x_coord: self.x_coords[idx],
                y_coord: self.y_coords[idx],
                action_combination: self.action_combinations[idx],
            })
        } else {
            None
        }
    }

    /// Returns the number of actions in the timeline.
    pub fn len(&self) -> usize {
        self.time_deltas.len()
    }
}

pub struct Action {
    pub time_delta: u64,
    pub x_coord: f32,
    pub y_coord: f32,
    pub action_combination: u32,
}


//TODO: Make tests