# VaeloriaRPG — Danh Sách Modpack Chính Thức (Horizon 26.4.1)

Toàn bộ danh sách dưới đây đã được kiểm thử **0 file missing, 0 cảnh báo mixin chữ cam**, chạy ổn định **77–132 FPS** trên RTX 2050 4GB + 8GB RAM.

---

## 1. Custom Native Rust Mods (Mã nguồn trong repo này)
| Mod ID | Phiên bản | Vai trò |
|---|---|---|
| `vaeloria` | `2.0.0` | Mod RPG cốt lõi: 6 Địa Danh Cố Định trên nền Terralith 3.0, 10 NPC + Đồng hành Lyra, La bàn Skyrim, Gió Dẫn Lối `[X]`, Vẽ Ấn Slow-Mo `[Z]`, Sổ Tay 4 Tab `[H]`, Lò Rèn Lắp Ráp, Bảng Ủy Thác, và tự tích hợp thay thế Damage Indicators / Jade / Detail Armor Bar / Trinkets / Zoomify / BetterHurtCam. |
| `rust_steve_model` | `0.1.0` | Clean-room native Rust Bedrock 1.12+ (`.geo.json` + `.animation.json` + Molang) 3D Player & Companion Model Engine (`[Y]` Model Picker + `custom_models/`). |

---

## 2. Community Horizon Mods (13 mod cài qua Horizon Launcher / Modrinth)
1. `appleskin_plus` — Hiển thị độ no & bão hòa thức ăn
2. `artifacts` — Cổ vật & phụ kiện phiêu lưu
3. `betterdungeons` — Cải tiến hầm ngục tự nhiên
4. `betterstrongholds` — Pháo đài End nâng cấp
5. `clutter` — Nội thất & vật trang trí RPG
6. `cortinas` — Rèm cửa & vải trang trí kiến trúc
7. `dawnoftime_jp` — Kiến trúc Nhật Bản / phương Đông (phù hợp vùng Kazenori)
8. `dmyxs_mob_health_bars` — Thanh máu quái 3D
9. `farmersdelight` — Nấu ăn & nông trại chiều sâu
10. `minimap_worldmap_waypoints_reworked` — Bản đồ nhỏ & điểm đánh dấu hành trình
11. `papillon_combat` — Cảm giác chiến đấu cận chiến mượt mà
12. `polytone_plus` — Hỗ trợ màu sắc & âm thanh môi trường mở rộng
13. `sophisticatedcore` — Thư viện nền cho vật phẩm lưu trữ

---

## 3. Worldgen Datapacks (Cài vào `saves/<world>/datapacks/`)
- **`Terralith_v3.0.0+26.4.zip`** — 100+ quần xã địa hình thực tế (núi tuyết cao, rừng lá thu, hẻm núi, 366 công trình).
- **`KEEB_Lush_Cave_Ruins.zip`** — 108 phế tích hang động tự nhiên.

---

## 4. Resource Packs (6 gói hoạt ảnh & âm thanh sống động)
1. `vaeloria_assets.zip` *(tự tạo bởi `tools/install_or_rebuild.ps1`)* — Giao diện, pixel-art 16×16/64×64, texture 3D cho `rust_steve_model`, tiếng Việt `vi_vn.json`, âm thanh RPG.
2. `FreshAnimations_v1.11.3_26.1+.zip` — Cử động & biểu cảm sinh động cho NPC/quái.
3. `Vocal Villagers 1.5` — 43 hiệu ứng giọng nói dân làng.
4. `Gentler Weather Sounds 2.3.0` — Tiếng mưa gió dịu nhẹ tự nhiên.
5. `Varied Weapons RP` — Ngoại hình vũ khí đa dạng.
6. `Fresh Hearts - Health Bar` — Thanh máu sắc nét phong cách RPG.
- *(Tùy chọn cài sẵn, tắt mặc định)* `Waifu Villagers` — Ngoại hình dân làng anime nếu muốn bật thủ công.

---

## 5. Shaders (Đã benchmark trên RTX 2050 4GB Vulkan)
- **Mặc định khuyến nghị:** `ComplementaryReimagined_r5.10.1.zip` *(nắng xuyên rừng & bóng đổ điện ảnh, ~78–132 FPS)*.
- **Siêu nhẹ cho máy RAM 8GB:** `softlight-2.4.1.hshader` *(~295–353 FPS)* hoặc `Papillon-Shaders-1.1.4.zip` *(~1.34 GB RAM)*.
- **Tùy chọn khác:** `Solas Shader V3.10.zip`, `ChocLite-V1.0.1.zip`.
