# Đối Chiếu Đồng Bộ Mod (`vaeloria/src/main/resources/data/vaeloria/story/`)

> Khi đưa Canon v3 vào mod, **không cần đổi mã địa danh hay cấu trúc map**. Tài liệu này chỉ dẫn cách map toàn bộ tài nguyên đang chạy trong mod sang bản v3 đa chủng tộc (không ghi tọa độ cứng trong lời thoại!).

## 1. Giữ Nguyên Toàn Bộ 23 Landmark Trong `landmarks.json` & 4 Đền Nghỉ
- **Thung lũng Solbrook:** `dinh_huong`, `gieng_co`, `doi_bia_reu`, `giengsau` · Đền: `shrine`.
- **Đồng Lúa Vàng:** `trai_dao_ngu`, `cot_trang` · Đền: `shrine_dongvang`.
- **Sông Liễu / Bến Liễu:** `cua_dap` · Đền: `shrine_benlieu`.
- **Rừng Phong Lâm:** `mo_co`, `phong_trang`.
- **Cao Nguyên Cối Gió:** `thap_canh`, `trai_cuop`, `to_dai_bang`, `coi_hong`.
- **Đầm Sậy:** `xom_hoang`, `cong_ngam`, `cong_co`, `phong_elena`.
- **Đồi Đá Trắng / Bạch Thành:** `mo_da`, `mo_dong`, `ham_bach`, `tru_an_nam`, `xuong_duc`, `cong_deo` · Đền: `shrine_bachthanh`.

## 2. Khớp 23 Quest Hiện Có Trong `quests.json`
| Nhóm | Mã quest | Cập nhật nhỏ khi đưa lên v3 |
| --- | --- | --- |
| Hồi 1 | `dem, sang, xe_den, dau_bun, gieng_sau, du_am` | Giữ nguyên nhịp; thêm 1 câu quên vặt của Hilda / Orin (Bán Lùn) / bà Maren; đổi câu Vaelen thoát sang đường cống hẹp bằng bom muối lạnh. |
| Hồi 2 | `bong_lua, ba_chia, ao_choang, cong_co, sanh_trang, duoi_dat, guong_quay, deo_suong` | Nêu rõ mẹ Lyra là Thủy Nhân (**Sabine**) ở `ba_chia`; đặt trưởng lão Elf **Thalarin (306 tuổi)** gần `phong_trang`; đặt quản đốc Người Lùn **Grimma** ở `mo_dong`; giới thiệu **Marek Vane** ở `mat_tich`; nhấn rõ chuyển tải #1 đẩy áp sang Kazenori ở `duoi_dat` / `deo_suong`. |
| Quest phụ | `doi_thoc, so_thuoc, mat_tich, con_moi, san_lon, san_huou, san_coc, net_tren_bia, duong_kiem` | Giữ nguyên mã; gắn `so_thuoc` với sổ trẻ lạc 384 ĐT, `net_tren_bia` với chữ vẽ mạch của Soren, `duong_kiem` với Cựu Binh lai Cự Nhân Lò. |

## 3. Ánh Xạ NPC Hiện Có Trong `npcs.json` (91 Khóa Thoại)
- **Solbrook:** `garrick, lyra, bram, maren, hilda, orin` *(Bán Lùn)*, `elara, tomas, milo, mina, kaito` *(Thủy Nhân)*, `fenn` *(Bán Elf)*, `lin` + `dan_banh, dan_det, dan_ong, dan_san, dan_da, dan_ruong, dan_ba, dan_cu, dan_co, dan_anh, dan_nho_a, dan_nho_b`.
- **Hội Tịch Mạch & Lính:** `vaelen, ao_tro_0..5, cuu_binh` *(Cự Nhân Lò lai)*, `linh_a, linh_b, linh_c`.
- **Đồng Lúa Vàng & Bến Liễu:** `thea, bernd, oda, falk, runa, anders, greta, lars, mika, joss, ilse, nela, yorick, brok, pella, sander, noor, berta, anselm, jonas, liv, finn, odile, harek` *(Thủy Nhân)*, `oswin`.
- **Bạch Thành & Học Viện:** `aldric, sybil, perrin, edda, osric, wynn, roderic, cadoc, beatrix, lucan, isolde, tobren, gaston, emeric, orla, lise, dorin, cosima, taliesin, borin, pip, selene, tho_da_a, tho_da_b, sinh_vien`.
- **Xuyên vùng:** `kaelen` *(Bán Elf Rừng Đỏ)*, `soren`. *(Các NPC mới như `Thalarin, Grimma, Renji, Kenji, Kinu, Mirella, Marek Vane, Zara, Tariq, Kasha, Safiya, Torvald, Ulf, Brynjar, Oren, Nori, Halvor, Vesper, Bác Bốn` sẽ được thêm khi mở Hồi 2 mở rộng và Hồi 3–5.)*

## 4. Các Mục Cần Sửa Trong `mod/story/docs.json` Khi Đồng Bộ Canon v3
1. `lenh_72`: đổi năm `372 ĐT` → **`380 ĐT`**, ghi rõ vụ sập mỏ đá phía nam Solbrook + vai trò của sư phụ Người Lùn **Thorm** (nếu cần nhắc).
2. `thu_elena`: thêm 1 câu nhắc việc gửi **Elara (13 tuổi)** theo đoàn buôn về Solbrook năm **384 ĐT**.
3. `nhiet_do`: tuổi Garrick `54` → **`58`**.
4. `mat_thu`: nêu tên thủ lĩnh **Marek Vane**.
5. `bia_phong`: rút gọn đúng giọng Garrick: *"Đưa tin không kịp. Xin lỗi cậu. — G."*
6. Bổ sung mới khi làm bản cập nhật: *Sổ trẻ lạc 384*, *Biên bản 3 ổ khóa 389*, *Ghi chép Thalarin 118 ĐT*, *Sổ Nhà Ngủ Đêm Đông 4/11/402*.

## 5. Gợi Ý Hiển Thị Chủng Tộc Nhẹ Nhàng Cho Minecraft (Phần cứng 8 GB RAM + RTX 2050)
- **Không cần cài mod model nặng:** dùng **skin & phụ kiện lớp thứ 2 (outer layer)** + kích thước Entity nhẹ (`Scale` 1.21.1!) để phân biệt ngay bằng mắt thường:
  - *Người Lùn:* `scale ≈ 0.78–0.82`, vai rộng, râu tết dày, tạp dề da/sắt.
  - *Cự Nhân Lò:* `scale ≈ 1.32–1.42`, da xám ấm, áo lông thú dày.
  - *Elf:* dáng mảnh (`slim`), tai nhọn trên lớp đầu, tóc sáng/xanh rêu/trắng ngà.
  - *Thủy Nhân:* da lam xám nhạt, mang vẽ tinh tế sau tai, áo chàm chống nước.
  - *Bán Thú Sa Cát:* tai cáo dài (Hồ Sa) hoặc vảy cát vàng cam trên gò má/cẳng tay (Lân Sa).
  - *Khôi Lỗi Còn Thức:* skin đá–đồng khảm khe vàng nhạt, mắt không chớp.
