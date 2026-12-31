//! Built-in Original Bedrock 1.12.0 `.geo.json` Skeletal Models for Rust Steve Model (RSM).
//! Every model here is genuine Minecraft Bedrock geometry JSON parsed by `BedrockGeometry::parse_geo_json`!

/// Anime Swordswoman / Cartographer Female Skeleton (Twin-Tails + Pleated Skirt + Fluttering Cape + Slim Arms)
pub const ANIME_FEMALE_GEO_JSON: &str = r###"{
  "format_version": "1.12.0",
  "minecraft:geometry": [
    {
      "description": {
        "identifier": "geometry.rsm.anime_female",
        "texture_width": 64,
        "texture_height": 64
      },
      "bones": [
        {
          "name": "body",
          "pivot": [0, 24, 0],
          "cubes": [
            { "origin": [-4, 12, -2], "size": [8, 12, 4], "uv": [16, 16] }
          ]
        },
        {
          "name": "head",
          "parent": "body",
          "pivot": [0, 24, 0],
          "cubes": [
            { "origin": [-4, 24, -4], "size": [8, 8, 8], "uv": [0, 0] },
            { "origin": [-4, 24, -4], "size": [8, 8, 8], "uv": [32, 0], "inflate": 0.45 }
          ]
        },
        {
          "name": "hair_left",
          "parent": "head",
          "pivot": [4.4, 30.5, 1.5],
          "rotation": [6, 0, -14],
          "cubes": [
            { "origin": [3.2, 20.5, 0.2], "size": [3, 10, 3], "uv": [0, 32] }
          ]
        },
        {
          "name": "hair_right",
          "parent": "head",
          "pivot": [-4.4, 30.5, 1.5],
          "rotation": [6, 0, 14],
          "cubes": [
            { "origin": [-6.2, 20.5, 0.2], "size": [3, 10, 3], "uv": [0, 32], "mirror": true }
          ]
        },
        {
          "name": "cape",
          "parent": "body",
          "pivot": [0, 23.2, 2.2],
          "rotation": [10, 0, 0],
          "cubes": [
            { "origin": [-5, 11.2, 2.0], "size": [10, 12, 1], "uv": [38, 34] }
          ]
        },
        {
          "name": "skirt",
          "parent": "body",
          "pivot": [0, 13, 0],
          "cubes": [
            { "origin": [-5, 7, -3], "size": [10, 6, 6], "uv": [16, 36] }
          ]
        },
        {
          "name": "right_arm",
          "parent": "body",
          "pivot": [-5, 22, 0],
          "cubes": [
            { "origin": [-7, 12, -2], "size": [3, 12, 4], "uv": [40, 16] }
          ]
        },
        {
          "name": "left_arm",
          "parent": "body",
          "pivot": [5, 22, 0],
          "cubes": [
            { "origin": [4, 12, -2], "size": [3, 12, 4], "uv": [40, 16], "mirror": true }
          ]
        },
        {
          "name": "right_leg",
          "pivot": [-2, 12, 0],
          "cubes": [
            { "origin": [-4, 0, -2], "size": [4, 12, 4], "uv": [0, 16] }
          ]
        },
        {
          "name": "left_leg",
          "pivot": [2, 12, 0],
          "cubes": [
            { "origin": [0, 0, -2], "size": [4, 12, 4], "uv": [0, 16], "mirror": true }
          ]
        }
      ]
    }
  ]
}"###;

/// Anime Adventurer / Blacksmith Male Skeleton (Layered Hair + Flowing Scarf/Cape + Coat Tail + Articulated Limbs)
pub const ANIME_MALE_GEO_JSON: &str = r###"{
  "format_version": "1.12.0",
  "minecraft:geometry": [
    {
      "description": {
        "identifier": "geometry.rsm.anime_male",
        "texture_width": 64,
        "texture_height": 64
      },
      "bones": [
        {
          "name": "body",
          "pivot": [0, 24, 0],
          "cubes": [
            { "origin": [-4, 12, -2], "size": [8, 12, 4], "uv": [16, 16] }
          ]
        },
        {
          "name": "head",
          "parent": "body",
          "pivot": [0, 24, 0],
          "cubes": [
            { "origin": [-4, 24, -4], "size": [8, 8, 8], "uv": [0, 0] },
            { "origin": [-4, 24, -4], "size": [8, 8, 8], "uv": [32, 0], "inflate": 0.5 }
          ]
        },
        {
          "name": "cape",
          "parent": "body",
          "pivot": [0, 23.0, 2.3],
          "rotation": [12, 0, 0],
          "cubes": [
            { "origin": [-5, 11.0, 2.1], "size": [10, 12, 1], "uv": [38, 34] }
          ]
        },
        {
          "name": "skirt",
          "parent": "body",
          "pivot": [0, 13, 0],
          "cubes": [
            { "origin": [-4.6, 8, -2.5], "size": [9.2, 5, 5], "uv": [16, 36] }
          ]
        },
        {
          "name": "right_arm",
          "parent": "body",
          "pivot": [-5.2, 22, 0],
          "cubes": [
            { "origin": [-7.5, 12, -2], "size": [3.5, 12, 4], "uv": [40, 16] }
          ]
        },
        {
          "name": "left_arm",
          "parent": "body",
          "pivot": [5.2, 22, 0],
          "cubes": [
            { "origin": [4.0, 12, -2], "size": [3.5, 12, 4], "uv": [40, 16], "mirror": true }
          ]
        },
        {
          "name": "right_leg",
          "pivot": [-2, 12, 0],
          "cubes": [
            { "origin": [-4, 0, -2], "size": [4, 12, 4], "uv": [0, 16] }
          ]
        },
        {
          "name": "left_leg",
          "pivot": [2, 12, 0],
          "cubes": [
            { "origin": [0, 0, -2], "size": [4, 12, 4], "uv": [0, 16], "mirror": true }
          ]
        }
      ]
    }
  ]
}"###;
