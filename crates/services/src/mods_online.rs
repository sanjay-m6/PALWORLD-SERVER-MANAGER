// Split from legacy src-tauri/src/commands/system.rs (online mod discovery & API installs).

use psm_core::models::SearchResult;

pub async fn download_and_install_mod_via_url(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    url: String,
    is_logic_mod: bool,
) -> Result<(), String> {
    let install_path = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_server_install_path(server_id)?
    };

    let base_path = std::path::PathBuf::from(&install_path);
    let paks_dir = base_path.join("Pal").join("Content").join("Paks");
    let dest_dir = if is_logic_mod {
        paks_dir.join("LogicMods")
    } else {
        paks_dir
    };

    std::fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("Failed to create mod directory: {}", e))?;

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    let mut file_name = String::new();
    if let Some(cd) = response.headers().get(reqwest::header::CONTENT_DISPOSITION) {
        if let Ok(cd_str) = cd.to_str() {
            if let Some(pos) = cd_str.find("filename=") {
                let filename_part = &cd_str[pos + 9..];
                let clean_filename = filename_part
                    .trim_matches('"')
                    .split(';')
                    .next()
                    .unwrap_or("")
                    .trim();
                if !clean_filename.is_empty() {
                    file_name = clean_filename.to_string();
                }
            }
        }
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Failed to read response body: {}", e))?;

    if file_name.is_empty() {
        let parsed_url = reqwest::Url::parse(&url).map_err(|e| e.to_string())?;
        file_name = parsed_url
            .path_segments()
            .and_then(|mut segments| segments.next_back())
            .unwrap_or("downloaded_mod.pak")
            .to_string();
    }

    let temp_dir = std::env::temp_dir();
    let temp_file_path = temp_dir.join(&file_name);
    std::fs::write(&temp_file_path, &bytes)
        .map_err(|e| format!("Failed to save temp file: {}", e))?;

    let is_zip = file_name.ends_with(".zip") || bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04]);
    if is_zip {
        // Create a temporary directory inside the server's install path to extract zip contents and analyze them
        let temp_import_dir = base_path.join("Temp_Download_Import");
        if temp_import_dir.exists() {
            let _ = std::fs::remove_dir_all(&temp_import_dir);
        }
        std::fs::create_dir_all(&temp_import_dir)
            .map_err(|e| format!("Failed to create temporary import directory: {}", e))?;

        let file = std::fs::File::open(&temp_file_path).map_err(|e| e.to_string())?;
        let mut archive =
            zip::ZipArchive::new(file).map_err(|e| format!("Invalid zip archive: {}", e))?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
            let outpath = match file.enclosed_name() {
                Some(path) => temp_import_dir.join(path),
                None => continue,
            };

            if (*file.name()).ends_with('/') {
                let _ = std::fs::create_dir_all(&outpath);
            } else {
                if let Some(p) = outpath.parent() {
                    let _ = std::fs::create_dir_all(p);
                }
                if let Ok(mut outfile) = std::fs::File::create(&outpath) {
                    let _ = std::io::copy(&mut file, &mut outfile);
                }
            }
        }

        // Check if there is an Info.json inside the extracted temp_import_dir
        if let Some(info_json_path) = crate::mods_workshop::find_info_json(&temp_import_dir) {
            log::info!("[DOWNLOAD] Found Info.json in downloaded ZIP, installing as official/registered mod");
            let mod_src_dir = info_json_path.parent().unwrap();

            // Read Info.json to get PackageName and modify InstallRule if is_logic_mod is requested
            let mut package_name = file_name.trim_end_matches(".zip").to_string();
            let mut info_val = None;
            if let Ok(info_content) = std::fs::read_to_string(&info_json_path) {
                if let Ok(mut info) = serde_json::from_str::<serde_json::Value>(&info_content) {
                    if let Some(name) = info.get("PackageName").and_then(|v| v.as_str()) {
                        package_name = name.to_string();
                    }

                    // If is_logic_mod is true, enforce that the pak file is registered under LogicMods in Info.json
                    let mut paks = Vec::new();
                    if let Some(arr) = info
                        .get("InstallRule")
                        .and_then(|r| r.get("Paks"))
                        .and_then(|a| a.as_array())
                    {
                        for item in arr {
                            if let Some(s) = item.as_str() {
                                paks.push(s.to_string());
                            }
                        }
                    }
                    if let Some(arr) = info
                        .get("InstallRule")
                        .and_then(|r| r.get("LogicMods"))
                        .and_then(|a| a.as_array())
                    {
                        for item in arr {
                            if let Some(s) = item.as_str() {
                                if !paks.contains(&s.to_string()) {
                                    paks.push(s.to_string());
                                }
                            }
                        }
                    }

                    if is_logic_mod {
                        if let Some(rule) = info.get_mut("InstallRule") {
                            if rule.is_object() {
                                rule["Paks"] = serde_json::json!(Vec::<String>::new());
                                rule["LogicMods"] = serde_json::json!(paks);
                            } else {
                                info["InstallRule"] = serde_json::json!({
                                    "Paks": Vec::<String>::new(),
                                    "LogicMods": paks
                                });
                            }
                        } else {
                            info["InstallRule"] = serde_json::json!({
                                "Paks": Vec::<String>::new(),
                                "LogicMods": paks
                            });
                        }
                    } else {
                        if let Some(rule) = info.get_mut("InstallRule") {
                            if rule.is_object() {
                                rule["Paks"] = serde_json::json!(paks);
                                rule["LogicMods"] = serde_json::json!(Vec::<String>::new());
                            } else {
                                info["InstallRule"] = serde_json::json!({
                                    "Paks": paks,
                                    "LogicMods": Vec::<String>::new()
                                });
                            }
                        } else {
                            info["InstallRule"] = serde_json::json!({
                                "Paks": paks,
                                "LogicMods": Vec::<String>::new()
                            });
                        }
                    }

                    info_val = Some(info);
                }
            }

            // Dest is Mods/Workshop/<package_name>
            let dest_dir = base_path.join("Mods").join("Workshop").join(&package_name);

            if dest_dir.exists() {
                let _ = std::fs::remove_dir_all(&dest_dir);
            }
            std::fs::create_dir_all(&dest_dir)
                .map_err(|e| format!("Failed to create Mods/Workshop directory: {}", e))?;

            let mut copied_files = Vec::new();
            crate::mods_workshop::copy_dir_contents(mod_src_dir, &dest_dir, &mut copied_files)
                .map_err(|e| format!("Failed to copy mod files to workshop directory: {}", e))?;

            // Write back the modified Info.json if we successfully updated it
            if let Some(info) = info_val {
                if let Ok(updated_info_str) = serde_json::to_string_pretty(&info) {
                    let _ = std::fs::write(dest_dir.join("Info.json"), updated_info_str);
                }
            }

            // Enable mod in PalModSettings.ini
            let ini_path = base_path.join("Mods").join("PalModSettings.ini");

            crate::mods_local::enable_mod_in_ini(&ini_path, &package_name)?;

            // Clean up temporary directory
            let _ = std::fs::remove_dir_all(&temp_import_dir);
        } else {
            // No Info.json found, copy paks to Paks or LogicMods based on is_logic_mod
            let mut paks = Vec::new();
            fn collect_paks(dir: &std::path::Path, paks: &mut Vec<std::path::PathBuf>) {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_dir() {
                            collect_paks(&path, paks);
                        } else if path.is_file()
                            && path.extension().map(|e| e == "pak").unwrap_or(false)
                        {
                            paks.push(path);
                        }
                    }
                }
            }
            collect_paks(&temp_import_dir, &mut paks);

            if paks.is_empty() {
                let _ = std::fs::remove_dir_all(&temp_import_dir);
                return Err("No .pak files found inside the selected zip archive.".to_string());
            }

            for pak_path in paks {
                if let Some(fname) = pak_path.file_name() {
                    let dest_path = dest_dir.join(fname);
                    std::fs::copy(&pak_path, &dest_path)
                        .map_err(|e| format!("Failed to copy pak file: {}", e))?;
                }
            }

            // Clean up temporary directory
            let _ = std::fs::remove_dir_all(&temp_import_dir);
        }
    } else {
        let mut final_file_name = file_name.clone();
        if !final_file_name.ends_with(".pak") {
            final_file_name = format!("{}.pak", final_file_name);
        }
        let dest_path = dest_dir.join(&final_file_name);
        std::fs::copy(&temp_file_path, &dest_path)
            .map_err(|e| format!("Failed to copy mod file: {}", e))?;
    }

    let _ = std::fs::remove_file(temp_file_path);

    Ok(())
}

fn safe_truncate(s: &str, max_chars: usize) -> String {
    let truncated: String = s.chars().take(max_chars).collect();
    if s.chars().count() > max_chars {
        format!("{}...", truncated.trim())
    } else {
        truncated
    }
}

async fn fetch_steam_workshop_details(
    client: &reqwest::Client,
    workshop_id: &str,
) -> Option<SearchResult> {
    let body = format!("itemcount=1&publishedfileids[0]={}", workshop_id);
    let resp: reqwest::Response = client
        .post("https://api.steampowered.com/ISteamRemoteStorage/GetPublishedFileDetails/v1/")
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(body)
        .send()
        .await
        .ok()?;

    let json: serde_json::Value = resp.json().await.ok()?;
    let details = json["response"]["publishedfiledetails"].as_array()?;
    let item = details.first()?;

    let publishedfileid = item["publishedfileid"].as_str()?;
    let result = item["result"].as_i64().unwrap_or(0);

    if publishedfileid.is_empty() || result != 1 {
        return None;
    }

    let title = item["title"].as_str().unwrap_or("").to_string();
    let description = item["description"].as_str().unwrap_or("").to_string();
    let raw_summary = item["short_description"]
        .as_str()
        .or(item["description"].as_str())
        .unwrap_or("");
    let summary = safe_truncate(raw_summary, 120);

    let downloads = item["subscriptions"]
        .as_i64()
        .or_else(|| {
            item["subscriptions"]
                .as_str()
                .and_then(|s: &str| s.parse::<i64>().ok())
        })
        .unwrap_or(0)
        .to_string();

    let picture_url = item["preview_url"].as_str().map(|s: &str| s.to_string());
    let url = format!(
        "https://steamcommunity.com/sharedfiles/filedetails/?id={}",
        publishedfileid
    );

    Some(SearchResult {
        name: format!("workshop_{}", publishedfileid),
        title,
        description,
        summary,
        author: "Workshop Creator".to_string(),
        downloads,
        rating: 4.8,
        category: "Steam Workshop".to_string(),
        compat: "v0.2.4.0+".to_string(),
        source: "steam".to_string(),
        url,
        download_url: None,
        picture_url,
        workshop_id: Some(publishedfileid.to_string()),
    })
}

async fn fetch_nexus_mod_details(
    client: &reqwest::Client,
    mod_id: i64,
    api_key: &str,
) -> Option<SearchResult> {
    let url = format!(
        "https://api.nexusmods.com/v1/games/palworld/mods/{}.json",
        mod_id
    );
    let resp: reqwest::Response = client
        .get(&url)
        .header("apikey", api_key)
        .send()
        .await
        .ok()?;
    let mod_info: serde_json::Value = resp.json().await.ok()?;

    let name = mod_info["name"].as_str()?;
    let summary = mod_info["summary"].as_str().unwrap_or("").to_string();
    let description = mod_info["description"].as_str().unwrap_or("").to_string();
    let author = mod_info["author"].as_str().unwrap_or("").to_string();
    let downloads = mod_info["mod_downloads"].as_i64().unwrap_or(0).to_string();
    let url = format!("https://www.nexusmods.com/palworld/mods/{}", mod_id);
    let picture_url = mod_info["picture_url"]
        .as_str()
        .map(|s: &str| s.to_string());

    Some(SearchResult {
        name: format!("nexus_{}.pak", mod_id),
        title: name.to_string(),
        description,
        summary: safe_truncate(&summary, 120),
        author,
        downloads,
        rating: 4.8,
        category: "Nexus Mods".to_string(),
        compat: "v0.2.4.0+".to_string(),
        source: "nexus".to_string(),
        url,
        download_url: None,
        picture_url,
        workshop_id: None,
    })
}

async fn fetch_curseforge_mod_details(
    client: &reqwest::Client,
    mod_id: i64,
    api_key: &str,
) -> Option<SearchResult> {
    let url = format!("https://api.curseforge.com/v1/mods/{}", mod_id);
    let resp: reqwest::Response = client
        .get(&url)
        .header("x-api-key", api_key)
        .send()
        .await
        .ok()?;
    let json: serde_json::Value = resp.json().await.ok()?;
    let item = &json["data"];

    let id = item["id"].as_i64()?;
    let title = item["name"].as_str()?.to_string();
    let raw_summary = item["summary"].as_str().unwrap_or("");
    let summary = safe_truncate(raw_summary, 120);
    let description = summary.clone();

    let author = item["authors"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|a| a["name"].as_str())
        .unwrap_or("CurseForge Creator")
        .to_string();

    let downloads = item["downloadCount"].as_i64().unwrap_or(0).to_string();
    let picture_url = item["logo"]["url"].as_str().map(|s: &str| s.to_string());
    let url = item["links"]["websiteUrl"]
        .as_str()
        .map(|s: &str| s.to_string())
        .unwrap_or_else(|| format!("https://www.curseforge.com/palworld/mods/{}", id));

    Some(SearchResult {
        name: format!("curseforge_{}.pak", id),
        title,
        description,
        summary,
        author,
        downloads,
        rating: 4.8,
        category: "CurseForge".to_string(),
        compat: "v0.2.4.0+".to_string(),
        source: "curseforge".to_string(),
        url,
        download_url: Some(id.to_string()),
        picture_url,
        workshop_id: None,
    })
}

async fn fetch_curseforge_search_single(
    client: &reqwest::Client,
    slug: &str,
    api_key: &str,
) -> Option<SearchResult> {
    let url = format!(
        "https://api.curseforge.com/v1/mods/search?gameId=825597&searchFilter={}&pageSize=1",
        urlencoding::encode(slug)
    );
    let resp: reqwest::Response = client
        .get(&url)
        .header("x-api-key", api_key)
        .send()
        .await
        .ok()?;
    let json: serde_json::Value = resp.json().await.ok()?;
    let data = json["data"].as_array()?;
    let item = data.first()?;

    let id = item["id"].as_i64()?;
    let title = item["name"].as_str()?.to_string();
    let raw_summary = item["summary"].as_str().unwrap_or("");
    let summary = safe_truncate(raw_summary, 120);
    let description = summary.clone();

    let author = item["authors"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|a| a["name"].as_str())
        .unwrap_or("CurseForge Creator")
        .to_string();

    let downloads = item["downloadCount"].as_i64().unwrap_or(0).to_string();
    let picture_url = item["logo"]["url"].as_str().map(|s: &str| s.to_string());
    let url = item["links"]["websiteUrl"]
        .as_str()
        .map(|s: &str| s.to_string())
        .unwrap_or_else(|| format!("https://www.curseforge.com/palworld/mods/{}", id));

    Some(SearchResult {
        name: format!("curseforge_{}.pak", id),
        title,
        description,
        summary,
        author,
        downloads,
        rating: 4.8,
        category: "CurseForge".to_string(),
        compat: "v0.2.4.0+".to_string(),
        source: "curseforge".to_string(),
        url,
        download_url: Some(id.to_string()),
        picture_url,
        workshop_id: None,
    })
}

async fn fetch_modrinth_details(
    client: &reqwest::Client,
    slug_or_id: &str,
) -> Option<SearchResult> {
    let url = format!("https://api.modrinth.com/v2/project/{}", slug_or_id);
    let resp: reqwest::Response = client
        .get(&url)
        .header("User-Agent", "PlaworldServerManager/1.0")
        .send()
        .await
        .ok()?;

    let hit: serde_json::Value = resp.json().await.ok()?;
    let title = hit["title"].as_str()?.to_string();
    let downloads = hit["downloads"].as_i64().unwrap_or(0).to_string();
    let desc = hit["description"].as_str().unwrap_or("").to_string();
    let project_id = hit["id"].as_str().unwrap_or("").to_string();
    let slug = hit["slug"].as_str().unwrap_or("").to_string();
    let url = format!("https://modrinth.com/mod/{}", slug);
    let picture_url = hit["icon_url"].as_str().map(|s: &str| s.to_string());

    let summary = safe_truncate(&desc, 120);

    let mut download_url = None;
    let versions_url = format!("https://api.modrinth.com/v2/project/{}/version", project_id);
    if let Ok(v_resp) = client.get(&versions_url).send().await {
        let v_json: Result<serde_json::Value, _> = v_resp.json().await;
        if let Ok(v_json_val) = v_json {
            if let Some(v_arr) = v_json_val.as_array() {
                if let Some(latest_version) = v_arr.first() {
                    if let Some(files) = latest_version["files"].as_array() {
                        if let Some(file) = files.first() {
                            if let Some(dl) = file["url"].as_str() {
                                download_url = Some(dl.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    Some(SearchResult {
        name: format!("{}.pak", slug),
        title,
        description: desc,
        summary,
        author: "Modrinth Creator".to_string(),
        downloads,
        rating: 4.9,
        category: "Modrinth".to_string(),
        compat: "v0.2.4.0+".to_string(),
        source: "modrinth".to_string(),
        url,
        download_url,
        picture_url,
        workshop_id: None,
    })
}

pub async fn search_mods_online(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    query: String,
) -> Result<Vec<SearchResult>, String> {
    let api_key = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_setting("nexus_api_key")?.unwrap_or_default()
    };

    let steam_key = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_setting("steam_api_key")?.unwrap_or_default()
    };

    let curseforge_key = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_setting("curseforge_api_key")?.unwrap_or_default()
    };

    let mut results = Vec::new();
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| e.to_string())?;

    let query_trimmed = query.trim();
    let is_numeric = query_trimmed.chars().all(|c| c.is_ascii_digit());
    let is_url = query_trimmed.starts_with("http://")
        || query_trimmed.starts_with("https://")
        || query_trimmed.contains(".com/");

    if is_url {
        // Parse URLs
        if query_trimmed.contains("steamcommunity.com/") {
            if let Some(pos) = query_trimmed.find("id=") {
                let id_str: String = query_trimmed[pos + 3..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if !id_str.is_empty() {
                    if let Some(res) = fetch_steam_workshop_details(&client, &id_str).await {
                        results.push(res);
                    }
                }
            }
        } else if query_trimmed.contains("nexusmods.com/") {
            if let Some(pos) = query_trimmed.find("/mods/") {
                let start = pos + 6;
                let id_str: String = query_trimmed[start..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if let Ok(id) = id_str.parse::<i64>() {
                    if !api_key.is_empty() {
                        if let Some(res) = fetch_nexus_mod_details(&client, id, &api_key).await {
                            results.push(res);
                        }
                    }
                }
            }
        } else if query_trimmed.contains("modrinth.com/mod/") {
            if let Some(pos) = query_trimmed.find("/mod/") {
                let slug: String = query_trimmed[pos + 5..]
                    .chars()
                    .take_while(|c| c != &'?' && c != &'/')
                    .collect();
                if !slug.is_empty() {
                    if let Some(res) = fetch_modrinth_details(&client, &slug).await {
                        results.push(res);
                    }
                }
            }
        } else if query_trimmed.contains("curseforge.com/palworld/mods/") {
            if let Some(pos) = query_trimmed.find("/mods/") {
                let slug: String = query_trimmed[pos + 6..]
                    .chars()
                    .take_while(|c| c != &'?' && c != &'/')
                    .collect();
                if !slug.is_empty() && !curseforge_key.is_empty() {
                    if let Some(res) =
                        fetch_curseforge_search_single(&client, &slug, &curseforge_key).await
                    {
                        results.push(res);
                    }
                }
            }
        }
    } else if is_numeric {
        // Query by numeric IDs on all systems

        // 1. Steam Workshop ID (all numeric queries can be checked on Steam Workshop publicly)
        if let Some(res) = fetch_steam_workshop_details(&client, query_trimmed).await {
            results.push(res);
        }

        // 2. Nexus Mod ID (requires api_key)
        if !api_key.is_empty() {
            if let Ok(id) = query_trimmed.parse::<i64>() {
                if let Some(res) = fetch_nexus_mod_details(&client, id, &api_key).await {
                    results.push(res);
                }
            }
        }

        // 3. CurseForge Mod ID (requires curseforge_key)
        if !curseforge_key.is_empty() {
            if let Ok(id) = query_trimmed.parse::<i64>() {
                if let Some(res) = fetch_curseforge_mod_details(&client, id, &curseforge_key).await
                {
                    results.push(res);
                }
            }
        }
    } else {
        // Fallback to text search across APIs

        // 1. Search Nexus Mods (if API key provided)
        if !api_key.is_empty() {
            // Fetch popular mods
            let popular_url = "https://api.nexusmods.com/v1/games/palworld/mods/trending.json";
            if let Ok(resp) = client
                .get(popular_url)
                .header("apikey", &api_key)
                .send()
                .await
            {
                if let Ok(arr) = resp.json::<serde_json::Value>().await {
                    if let Some(mods) = arr.as_array() {
                        for m in mods {
                            let name = m["name"].as_str().unwrap_or("");
                            let summary = m["summary"].as_str().unwrap_or("");
                            let description = m["description"].as_str().unwrap_or("");
                            let author = m["author"].as_str().unwrap_or("");
                            let mod_id = m["mod_id"].as_i64().unwrap_or(0);
                            let picture_url = m["picture_url"].as_str().map(|s| s.to_string());

                            let query_lower = query_trimmed.to_lowercase();
                            if query_lower == "pal"
                                || name.to_lowercase().contains(&query_lower)
                                || summary.to_lowercase().contains(&query_lower)
                            {
                                let item_name = format!("nexus_{}.pak", mod_id);
                                if !results.iter().any(|r: &SearchResult| r.name == item_name) {
                                    results.push(SearchResult {
                                        name: item_name,
                                        title: name.to_string(),
                                        description: description.to_string(),
                                        summary: safe_truncate(summary, 120),
                                        author: author.to_string(),
                                        downloads: m["mod_downloads"]
                                            .as_i64()
                                            .unwrap_or(0)
                                            .to_string(),
                                        rating: 4.8,
                                        category: "Nexus Mods".to_string(),
                                        compat: "v0.2.4.0+".to_string(),
                                        source: "nexus".to_string(),
                                        url: format!(
                                            "https://www.nexusmods.com/palworld/mods/{}",
                                            mod_id
                                        ),
                                        download_url: None,
                                        picture_url,
                                        workshop_id: None,
                                    });
                                }
                            }
                        }
                    }
                }
            }

            // Fetch latest added mods
            let latest_url = "https://api.nexusmods.com/v1/games/palworld/mods/latestadded.json";
            if let Ok(resp) = client
                .get(latest_url)
                .header("apikey", &api_key)
                .send()
                .await
            {
                if let Ok(arr) = resp.json::<serde_json::Value>().await {
                    if let Some(mods) = arr.as_array() {
                        for m in mods {
                            let name = m["name"].as_str().unwrap_or("");
                            let summary = m["summary"].as_str().unwrap_or("");
                            let description = m["description"].as_str().unwrap_or("");
                            let author = m["author"].as_str().unwrap_or("");
                            let mod_id = m["mod_id"].as_i64().unwrap_or(0);
                            let picture_url = m["picture_url"].as_str().map(|s| s.to_string());

                            let query_lower = query_trimmed.to_lowercase();
                            if query_lower == "pal"
                                || name.to_lowercase().contains(&query_lower)
                                || summary.to_lowercase().contains(&query_lower)
                            {
                                let item_name = format!("nexus_{}.pak", mod_id);
                                if !results.iter().any(|r: &SearchResult| r.name == item_name) {
                                    results.push(SearchResult {
                                        name: item_name,
                                        title: name.to_string(),
                                        description: description.to_string(),
                                        summary: safe_truncate(summary, 120),
                                        author: author.to_string(),
                                        downloads: m["mod_downloads"]
                                            .as_i64()
                                            .unwrap_or(0)
                                            .to_string(),
                                        rating: 4.8,
                                        category: "Nexus Mods".to_string(),
                                        compat: "v0.2.4.0+".to_string(),
                                        source: "nexus".to_string(),
                                        url: format!(
                                            "https://www.nexusmods.com/palworld/mods/{}",
                                            mod_id
                                        ),
                                        download_url: None,
                                        picture_url,
                                        workshop_id: None,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        // 2. Search Modrinth (Public API)
        let modrinth_url = format!(
            "https://api.modrinth.com/v2/search?query={}&facets=%5B%5B%22game:palworld%22%5D%5D",
            urlencoding::encode(query_trimmed)
        );
        if let Ok(response) = client.get(&modrinth_url).send().await {
            if let Ok(modrinth_res) = response.json::<serde_json::Value>().await {
                if let Some(hits) = modrinth_res["hits"].as_array() {
                    for hit in hits {
                        let title = hit["title"].as_str().unwrap_or("").to_string();
                        let author = hit["author"].as_str().unwrap_or("").to_string();
                        let downloads = hit["downloads"].as_i64().unwrap_or(0).to_string();
                        let desc = hit["description"].as_str().unwrap_or("").to_string();
                        let project_id = hit["project_id"].as_str().unwrap_or("").to_string();
                        let slug = hit["slug"].as_str().unwrap_or("").to_string();
                        let url = format!("https://modrinth.com/mod/{}", slug);
                        let picture_url = hit["icon_url"].as_str().map(|s| s.to_string());

                        let summary = safe_truncate(&desc, 120);

                        let mut download_url = None;
                        let versions_url =
                            format!("https://api.modrinth.com/v2/project/{}/version", project_id);
                        if let Ok(v_resp) = client.get(&versions_url).send().await {
                            if let Ok(v_json) = v_resp.json::<serde_json::Value>().await {
                                if let Some(v_arr) = v_json.as_array() {
                                    if let Some(latest_version) = v_arr.first() {
                                        if let Some(files) = latest_version["files"].as_array() {
                                            if let Some(file) = files.first() {
                                                if let Some(dl) = file["url"].as_str() {
                                                    download_url = Some(dl.to_string());
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        results.push(SearchResult {
                            name: format!("{}.pak", slug),
                            title,
                            description: desc,
                            summary,
                            author,
                            downloads,
                            rating: 4.9,
                            category: "Modrinth".to_string(),
                            compat: "v0.2.4.0+".to_string(),
                            source: "modrinth".to_string(),
                            url,
                            download_url,
                            picture_url,
                            workshop_id: None,
                        });
                    }
                }
            }
        }

        // 3. Search Steam Workshop (if API key provided)
        if !steam_key.is_empty() {
            let steam_url = format!(
                "https://api.steampowered.com/IPublishedFileService/QueryFiles/v1/?key={}&query_type=0&page=1&numperpage=20&appid=1623730&creator_appid=1623730&search_text={}&return_short_description=1&return_metadata=1",
                steam_key,
                urlencoding::encode(query_trimmed)
            );

            if let Ok(resp) = client.get(&steam_url).send().await {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if let Some(details) = json["response"]["publishedfiledetails"].as_array() {
                        for item in details {
                            let publishedfileid = item["publishedfileid"].as_str().unwrap_or("");
                            if publishedfileid.is_empty() {
                                continue;
                            }

                            let title = item["title"].as_str().unwrap_or("").to_string();
                            let description =
                                item["description"].as_str().unwrap_or("").to_string();
                            let raw_summary = item["short_description"]
                                .as_str()
                                .or(item["description"].as_str())
                                .unwrap_or("");
                            let summary = safe_truncate(raw_summary, 120);

                            let downloads = item["subscriptions"]
                                .as_i64()
                                .or_else(|| {
                                    item["subscriptions"].as_str().and_then(|s| s.parse().ok())
                                })
                                .unwrap_or(0)
                                .to_string();

                            let picture_url = item["preview_url"].as_str().map(|s| s.to_string());
                            let url = format!(
                                "https://steamcommunity.com/sharedfiles/filedetails/?id={}",
                                publishedfileid
                            );

                            results.push(SearchResult {
                                name: format!("workshop_{}", publishedfileid),
                                title,
                                description,
                                summary,
                                author: "Workshop Creator".to_string(),
                                downloads,
                                rating: 4.8,
                                category: "Steam Workshop".to_string(),
                                compat: "v0.2.4.0+".to_string(),
                                source: "steam".to_string(),
                                url,
                                download_url: None,
                                picture_url,
                                workshop_id: Some(publishedfileid.to_string()),
                            });
                        }
                    }
                }
            }
        }

        // 4. Search CurseForge (if API key provided)
        if !curseforge_key.is_empty() {
            let curseforge_url = format!(
                "https://api.curseforge.com/v1/mods/search?gameId=825597&searchFilter={}&pageSize=20",
                urlencoding::encode(query_trimmed)
            );

            if let Ok(resp) = client
                .get(&curseforge_url)
                .header("x-api-key", &curseforge_key)
                .send()
                .await
            {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if let Some(data) = json["data"].as_array() {
                        for item in data {
                            let id = item["id"].as_i64().unwrap_or(0);
                            if id == 0 {
                                continue;
                            }

                            let title = item["name"].as_str().unwrap_or("").to_string();
                            let raw_summary = item["summary"].as_str().unwrap_or("");
                            let summary = safe_truncate(raw_summary, 120);
                            let description = summary.clone();

                            let author = item["authors"]
                                .as_array()
                                .and_then(|arr| arr.first())
                                .and_then(|a| a["name"].as_str())
                                .unwrap_or("CurseForge Creator")
                                .to_string();

                            let downloads = item["downloadCount"].as_i64().unwrap_or(0).to_string();
                            let picture_url = item["logo"]["url"].as_str().map(|s| s.to_string());
                            let url = item["links"]["websiteUrl"]
                                .as_str()
                                .map(|s| s.to_string())
                                .unwrap_or_else(|| {
                                    format!("https://www.curseforge.com/palworld/mods/{}", id)
                                });

                            results.push(SearchResult {
                                name: format!("curseforge_{}.pak", id),
                                title,
                                description,
                                summary,
                                author,
                                downloads,
                                rating: 4.8,
                                category: "CurseForge".to_string(),
                                compat: "v0.2.4.0+".to_string(),
                                source: "curseforge".to_string(),
                                url,
                                download_url: Some(id.to_string()),
                                picture_url,
                                workshop_id: None,
                            });
                        }
                    }
                }
            }
        }
    }

    Ok(results)
}

pub async fn download_nexus_mod_via_api(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    mod_id: i64,
    api_key: String,
    is_logic_mod: bool,
) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| e.to_string())?;

    let files_url = format!(
        "https://api.nexusmods.com/v1/games/palworld/mods/{}/files.json",
        mod_id
    );
    let files_resp = client
        .get(&files_url)
        .header("apikey", &api_key)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch mod files list: {}", e))?;

    let files_json = files_resp
        .json::<serde_json::Value>()
        .await
        .map_err(|e| format!("Failed to parse files JSON: {}", e))?;

    if let Some(msg) = files_json["message"].as_str() {
        return Err(format!("Nexus Mods API error: {}", msg));
    }

    let files_list = files_json["files"]
        .as_array()
        .ok_or_else(|| "No files found for this mod".to_string())?;

    let primary_file = files_list
        .first()
        .ok_or_else(|| "No files found".to_string())?;

    let file_id = primary_file["file_id"]
        .as_i64()
        .ok_or_else(|| "Invalid file ID".to_string())?;

    let dl_link_url = format!(
        "https://api.nexusmods.com/v1/games/palworld/mods/{}/files/{}/download_link.json",
        mod_id, file_id
    );
    let dl_link_resp = client
        .get(&dl_link_url)
        .header("apikey", &api_key)
        .send()
        .await
        .map_err(|e| format!("Failed to request download link: {}", e))?;

    let dl_link_json = dl_link_resp
        .json::<serde_json::Value>()
        .await
        .map_err(|e| format!("Failed to parse download link JSON: {}", e))?;

    if let Some(msg) = dl_link_json["message"].as_str() {
        return Err(format!("Nexus Mods API error: {}", msg));
    }

    let links = dl_link_json
        .as_array()
        .ok_or_else(|| "Download links response is invalid".to_string())?;

    let download_info = links
        .first()
        .ok_or_else(|| "No download link returned".to_string())?;

    let download_url = download_info["URI"]
        .as_str()
        .ok_or_else(|| "Invalid download link URI".to_string())?;

    download_and_install_mod_via_url(state, server_id, download_url.to_string(), is_logic_mod)
        .await?;

    Ok(())
}

pub async fn download_curseforge_mod_via_api(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    mod_id: i64,
    api_key: String,
    is_logic_mod: bool,
) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| e.to_string())?;

    // 1. Get files list for this mod
    let files_url = format!("https://api.curseforge.com/v1/mods/{}/files", mod_id);
    let files_resp = client
        .get(&files_url)
        .header("x-api-key", &api_key)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch CurseForge files list: {}", e))?;

    let files_json = files_resp
        .json::<serde_json::Value>()
        .await
        .map_err(|e| format!("Failed to parse CurseForge files JSON: {}", e))?;

    let files_list = files_json["data"]
        .as_array()
        .ok_or_else(|| "No files found for this CurseForge mod".to_string())?;

    let primary_file = files_list
        .first()
        .ok_or_else(|| "No files found on CurseForge".to_string())?;

    let file_id = primary_file["id"]
        .as_i64()
        .ok_or_else(|| "Invalid file ID".to_string())?;

    // 2. Get download URL
    let dl_link_url = format!(
        "https://api.curseforge.com/v1/mods/{}/files/{}/download-url",
        mod_id, file_id
    );
    let dl_link_resp = client
        .get(&dl_link_url)
        .header("x-api-key", &api_key)
        .send()
        .await
        .map_err(|e| format!("Failed to request CurseForge download link: {}", e))?;

    let dl_link_json = dl_link_resp
        .json::<serde_json::Value>()
        .await
        .map_err(|e| format!("Failed to parse CurseForge download link JSON: {}", e))?;

    let download_url = dl_link_json["data"]
        .as_str()
        .ok_or_else(|| "Invalid download link returned by CurseForge".to_string())?;

    // 3. Download and install
    download_and_install_mod_via_url(state, server_id, download_url.to_string(), is_logic_mod)
        .await?;

    Ok(())
}
