use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationNode {
    pub id: String,
    pub name: String,
    pub level: String, // COLLEGE | CAMPUS | BUILDING | FLOOR | ROOM | ASSET
    pub parent_id: Option<String>,
    pub human_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampusHierarchy {
    pub organization_name: String,
    pub campuses: Vec<CampusNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampusNode {
    pub id: String,
    pub name: String,
    pub buildings: Vec<BuildingNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingNode {
    pub id: String,
    pub name: String,
    pub floors: Vec<FloorNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloorNode {
    pub id: String,
    pub name: String,
    pub rooms: Vec<RoomNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomNode {
    pub id: String,
    pub name: String,
    pub human_path: String,
    pub assets: Vec<String>,
}

pub fn get_default_college_hierarchy() -> CampusHierarchy {
    CampusHierarchy {
        organization_name: "St. Jude Campus & Engineering Institute".to_string(),
        campuses: vec![
            CampusNode {
                id: "campus-main".to_string(),
                name: "Main Academic Campus".to_string(),
                buildings: vec![
                    BuildingNode {
                        id: "bldg-block-a".to_string(),
                        name: "Block A - Administrative & Tech Wing".to_string(),
                        floors: vec![
                            FloorNode {
                                id: "floor-a-1".to_string(),
                                name: "1st Floor".to_string(),
                                rooms: vec![
                                    RoomNode {
                                        id: "room-a-101".to_string(),
                                        name: "Room A-101 (Dean's Office)".to_string(),
                                        human_path: "Main Campus > Block A > 1st Floor > Room A-101".to_string(),
                                        assets: vec!["AC-101".to_string()],
                                    }
                                ],
                            }
                        ],
                    },
                    BuildingNode {
                        id: "bldg-block-b".to_string(),
                        name: "Block B - Science & Science Lab Building".to_string(),
                        floors: vec![
                            FloorNode {
                                id: "floor-b-2".to_string(),
                                name: "2nd Floor".to_string(),
                                rooms: vec![
                                    RoomNode {
                                        id: "room-b-204".to_string(),
                                        name: "Room B-204 (HVAC Lab)".to_string(),
                                        human_path: "Main Campus > Block B > 2nd Floor > Room B-204".to_string(),
                                        assets: vec!["AC-204".to_string(), "B-14".to_string()],
                                    }
                                ],
                            }
                        ],
                    }
                ],
            }
        ],
    }
}
