# Dư Âm Đại Lục: Vaeloria (`VaeloriaRPG`) + Rust Steve Model (`rust_steve_model`)

> **Hệ sinh thái RPG tuyến tính + Engine Model 3D Bedrock thuần Rust** dành cho **Horizon 26.4.1** (bản viết lại Minecraft Java Edition bằng Rust).  
> Tối ưu chạy mượt **77–132 FPS** trên máy tầm trung (**Ryzen 5 7535HS · NVIDIA RTX 2050 4GB Vulkan · 8GB RAM**) ngay cả khi bật **Terralith 3.0** + **Complementary Reimagined Shader** + **Fresh Animations**.

---

## 1. Kiến Trúc Project (2 Mod Rust Thuần + Data & Tools)

| Thành phần | Thư mục | Mô tả |
|---|---|---|
| **`vaeloria` (v2.0)** | [`mods/vaeloria/`](mods/vaeloria/) | Mod RPG cốt lõi viết bằng Rust (`horizon-mod-api 0.2`): tự động dựng **6 Địa Danh Cố Định** trên nền địa hình thực tế **Terralith 3.0**, hệ thống **10 NPC có câu chuyện & hội thoại bấm chuột**, **Đồng hành Lyra**, **La bàn Skyrim**, **Gió Dẫn Lối `[X]`**, **Vẽ Ấn Slow-Mo `[Z]`**, **Lò Rèn Lắp Ráp**, **Bảng Ủy Thác**, **Thử Mạch Thiên Phú S/A/B/C**, và tự tích hợp thay thế các tính năng *Damage Indicators / Jade / Detail Armor Bar / Trinkets / Zoomify / BetterHurtCam* không cần mixin. |
| **`rust_steve_model` (v0.1)** | [`mods/rust_steve_model/`](mods/rust_steve_model/) | **Clean-room native Rust Bedrock 1.12+ 3D Model Engine** (lấy cảm hứng từ Yes Steve Model, 100% mã nguồn mở thuần Rust): tự parse `.geo.json` (Box-UV & Per-Face UV, xương lồng cấp, pivot/rotation/mirror/inflate) + `.animation.json` + **Molang**, cache trên GPU qua `keep_model`/`kept_model`, thay thế mô hình 3D cho **Người Chơi (`render_player_pre`)** và **Đồng Hành Lyra + Chú Garrick (`render_living_pre`)**, kèm bảng chọn chuột **`[Y]`** và nạp nóng thư mục `custom_models/`. |
| **Core Simulation Crate** | [`src/`](src/) | Thư viện logic cân bằng RPG (`vaeloria_engine`) tách biệt để kiểm thử đơn vị bằng `cargo test` (**17/17 PASS**). |
| **RPG Data & Assets** | [`data/`](data/) & [`modpack/`](modpack/) | Dữ liệu JSON cốt truyện Chương 1, 10 NPC, 30+ nhiệm vụ/ủy thác, kinh tế, 8 nhánh thiên phú, bảng nguyên tố, texture pixel-art 16×16/64×64, gói `vaeloria_assets` và tiếng Việt `vi_vn.json`. |
| **Automation & Tools** | [`tools/`](tools/) | `install_or_rebuild.ps1` (validate + test + đóng gói `.hmod`/`.zip` + `native-build` 1 click), `import_bedrock_model.py`, `generate_rsm_skins.py`, `generate_pixel_art.py`, `balance_sim.py`, `validate_all_data.py`, `voice_gen.py`. |

---

## 2. Thế Giới Cố Định 6 Địa Danh Trên Nền Địa Hình Thực Tế (Terralith 3.0)

Thay vì để thế giới hoàn toàn ngẫu nhiên kiểu vanilla hoặc phẳng nhân tạo, **Vaeloria v2.0** kết hợp:
- **Địa hình tự nhiên thực tế bên ngoài:** `Terralith 3.0.0+26.4` (100+ quần xã núi tuyết cao, rừng lá thu, hẻm núi sâu) + `KEEB Lush Cave Ruins` (108 phế tích hang động).
- **6 Địa Danh Cố Định cốt truyện** tự động đổ móng đá tựa địa hình sâu 8 khối (không lơ lửng trên vách núi) & dịch chuyển nhanh 1-click trong **Sổ Tay `[H]` → Tab 1**:
  1. **Thung Lũng Solbrook** *(Khởi đầu — 20.218 khối)*: Xưởng Rèn Chú Garrick, Quảng Trường Bảng Ủy Thác, Quán Trọ Đèn Lồng, Đồi Bia Rêu Thử Mạch & 10 NPC có tên.
  2. **Bạch Thành Aurelia**: Thành cổ đá trắng cột trụ kiểu đế chế phương Bắc.
  3. **Cổng Torii Sương Mù Kazenori**: Đền gỗ đỏ & cầu mái cong trên núi rừng phương Đông.
  4. **Ốc Đảo Hổ Phách Qasir**: Chợ vòm cát vàng & hồ nước sa mạc phía Nam.
  5. **Pháo Đài Lò Sưởi Skjold**: Thành lũy gỗ thông & ngọn hải đăng tuyết phương Bắc.
  6. **Khe Nứt Dư Âm (Aether Rift)**: Tháp pha lê tím cao 20 khối & tàn tích trôi nổi (đấu trường Boss).

---

## 3. Cách Chơi Ngay Trên Horizon Launcher (Không Cần Gõ Lệnh!)

1. Mở **Horizon Launcher** → chọn Instance **`VaeloriaRPG`** (chi tiết đầy đủ toàn bộ modpack xem tại [`modpack/MODLIST.md`](modpack/MODLIST.md)):
   - **15 mod tương thích 100% (0 file missing, 0 cảnh báo chữ cam):** `vaeloria`, `rust_steve_model`, `artifacts`, `betterdungeons`, `betterstrongholds`, `clutter`, `cortinas`, `dawnoftime_jp`, `dmyxs_mob_health_bars`, `farmersdelight`, `minimap_worldmap_waypoints_reworked`, `papillon_combat`, `polytone_plus`, `sophisticatedcore`, `appleskin_plus`.
   - **6 gói hoạt ảnh & âm thanh sống động bật sẵn:** `Fresh Animations`, `Vocal Villagers`, `Gentler Weather Sounds`, `Varied Weapons`, `Fresh Hearts`, `vaeloria_assets.zip` *(kèm tùy chọn `Waifu Villagers` cài sẵn nếu muốn tự bật)*.
   - **Shader mặc định:** `ComplementaryReimagined_r5.10.1.zip` *(cài sẵn thêm `softlight-2.4.1.hshader`, `Papillon-Shaders-1.1.4.zip`, `Solas Shader V3.10.zip`, `ChocLite-V1.0.1.zip`)*.
2. Bấm **Play** → mở thế giới **`Vaeloria_Solbrook_Ch1`** (hoặc tạo thế giới Survival mới: mod tự động dựng Thung Lũng Solbrook, tự trao **8 món Đồ Tân Thủ** vào thanh đồ và đặt bạn ngay trước mặt **Chú Garrick** với dấu **`[!]` vàng 3D**!).

---

## 4. Bảng Phím RPG (100% Không Trùng Phím `K` Tắt Shader!)

| Phím / Thao tác | Chức năng |
|---|---|
| **`Chuột Phải`** | Tương tác trực tiếp 10 NPC Solbrook, Sổ Tay (Slot 9), Đe Rèn / Bàn Rèn (Lò Rèn), Bục Đọc Sách (Bảng Ủy Thác), Phiến Đá Thử Mạch. |
| **`H`** | Mở **Sổ Tay Lữ Khách 4 Tab** (`[1]` Nhiệm Vụ & Dịch Chuyển 6 Địa Danh · `[2]` Thiên Phú & Chỉ Số · `[3]` 3 Ô Cổ Vật & Ngoại Trang · `[4]` Bách Khoa). |
| **`Y`** | Mở **Rust Steve Model Picker** — bấm chuột đổi model 3D (`vaeloria_aria`, `vaeloria_kael`, `lyra_starlight`, `garrick_smith`, Steve gốc), bật/tắt model 3D cho Lyra & Garrick, nạp lại `custom_models/`. |
| **`V`** | **Né Đòn (Dodge Roll)** — 0.25s bất tử + lướt tới trước. |
| **`Z`** | **Vẽ Ấn Không Trung (Slow-Mo 30%)** — bấm chuột nối 3 nút trên vòng Lục Giác hoặc bấm 5 nút kết ấn nhanh. |
| **`X`** | **Làn Gió Dẫn Lối (Guiding Aether Wind)** — luồng hạt ánh sáng dẫn thẳng tới mục tiêu nhiệm vụ hiện tại. |
| **`C`** | **Phóng To Mượt (RPG Zoom)** — giữ phím để ngắm xa (thay `Zoomify`). |
| **`F5`** | Chuyển góc nhìn người thứ 3 để ngắm model 3D của Rust Steve Model. |
| **`ESC`** | Đóng mọi màn hình RPG. |

**Lệnh nhanh tùy chọn:** `/rsm`, `/rsm set <vaeloria_aria|vaeloria_kael|lyra_starlight|garrick_smith|vanilla>`, `/rsm npc <on|off>`, `/rsm reload`, `/vl setup`, `/vl boss`, `/vl bounty`, `/vl forge`, `/vl vanan`, `/vl lockpick 72`, `/unstuck`.

---

## 5. Thêm Model 3D Blockbench / Bedrock Tự Tạo Vào `rust_steve_model`

Bạn có thể tạo hoặc tải bất kỳ model Minecraft Bedrock mã nguồn mở nào (`.geo.json` + tùy chọn `.animation.json` + texture `.png`) từ Blockbench và nạp vào game mà không cần biên dịch lại Rust:

```powershell
python tools\import_bedrock_model.py "C:\duong\dan\toi\folder_model" --name ten_model_cua_ban
```

Sau đó trong game bấm **`[Y]` → `↻ Nạp Lại Folder`** (hoặc gõ `/rsm reload`)!

---

## 6. Build & Kiểm Thử Từ Mã Nguồn

Yêu cầu: **Horizon Launcher (26.4.1)** đã cài Rust toolchain tích hợp (`horizon-launcher rust install`) + **Python 3.10+**.

```powershell
# Chạy toàn bộ: kiểm tra cân bằng + validate JSON + cargo test (17/17) + đóng gói .hmod + native-build Horizon
powershell -ExecutionPolicy Bypass -File tools\install_or_rebuild.ps1
```

### Tùy chọn Lồng Tiếng TTS & Dọn Rust Tạm
```powershell
# Tạo lồng tiếng .ogg tự động (tùy chọn)
$env:ELEVENLABS_API_KEY = "YOUR_KEY_HERE"
python tools\voice_gen.py --provider elevenlabs

# Dọn Rust tạm lấy lại ~1.5-2 GB ổ C sau khi build xong (game vẫn chạy bình thường)
& "$env:LOCALAPPDATA\Programs\Horizon Launcher\horizon-launcher.exe" rust remove
```

---

## Giấy Phép
Mã nguồn custom mods (`vaeloria`, `rust_steve_model`), kịch bản, dữ liệu RPG và công cụ trong repo này phát hành theo giấy phép **MIT**. Các mod, shader, datapack và resourcepack bên thứ ba thuộc bản quyền của tác giả gốc trên Modrinth và không đóng gói file nhị phân bên thứ ba trong repo này.
