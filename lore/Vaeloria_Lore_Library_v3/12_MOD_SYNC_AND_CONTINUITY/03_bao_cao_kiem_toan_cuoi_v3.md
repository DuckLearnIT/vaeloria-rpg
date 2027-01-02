# Báo Cáo Kiểm Toán Logic Cuối Cùng — Vaeloria Lore Library v3.0

> Thực hiện sau khi hoàn tất bộ bản đồ hữu cơ, Bản đồ Khám phá 48 điểm và bản đồ HTML tương tác (`vaeloria_interactive_map.html`). Toàn bộ 43 file `.md` gốc + 3 file bản đồ kỹ thuật (`settlements.json`, `pois_exploration.json`, `vaeloria_interactive_map.html`) đã được rà chéo 4 luồng độc lập cùng script tự động.

## 1. Các Mâu Thuẫn Đã Phát Hiện & Sửa Triệt Để

### A. Mốc thời gian, Toán học & Quy luật thế giới
1. **Phân tách mốc `0 ĐT` và `~22 ĐT` (Biển Bão & Đồi Muối Hoang):** Khóa thống nhất `0 ĐT` = *Đêm Trời Sáng*; `~22 ĐT` (triều **Vespera** đời đầu `22–62 ĐT`, dòng Chủ Cửi nắm quyền tới `118 ĐT`) = đảo van một chiều, hút cạn **Đồi Muối Hoang**, đóng **Biển Bão** (~380 năm tới 402 ĐT) và chôn **Thuyền Chôn Cát**. Tách bạch với **284 năm** *Khóa Gánh Áp* (từ `118 ĐT`).
2. **Độ trễ sóng áp giữa các Hồi:** Điều chỉnh mốc Hồi 3 (`3/10–18/10`) và Hồi 4 (`25/10–1/11`) khớp độ trễ vật lý truyền qua đá vôi (3–4 ngày) và cát nén (~7 ngày) trong `01_COSMOLOGY_AND_HISTORY/01_van_mach_va_quy_luat_vat_ly.md`.
3. **Đồng bộ `372 ĐT` (Cổng Đèo Sương) vs `380 ĐT` (Lệnh #72):** Bổ sung dòng sự kiện `372 ĐT` vào `02_nien_bieu_chuan_va_bang_tuoi.md` và `00_bang_khoa_canon.md`.
4. **Sửa lỗi `25% → 100%` gắn nhầm năm `395 ĐT`** trong `04_RACES_AND_CULTURES/04_nguoi_lun_va_cu_nhan_lo.md` (giữ chuỗi `25→33→50→100%` đúng cho năm `402 ĐT`).
5. **Quy mô thời lượng & số nhiệm vụ Trung Thành:** Đồng bộ bảng thời lượng ở `01/04_doi_song_tien_te_le_hoi_va_giong_thoai.md` với `02/00_chuoi_nhan_qua_va_4_ket_cuc.md` (`47–52 giờ` chính tuyến + hậu truyện) và sửa `4` → `6 Lòng Trung Thành`.
6. **Tổng quân số phe đối trọng (`06/01`):** `~135–150` → **`~180 người`** (`135` Hội Tịch Mạch + `~45` Hội Dệt Lại).
7. **Quy đổi giá hàng biên giới (`06/02`):** Cân lại tỷ lệ `2 bao lúa mạch = 1 gói trà sương` và `1 thỏi Sắt Sương ≈ 1,3 lọ thuốc giải` để triệt tiêu chênh lệch giá 74%.
8. **Số lượng Boss (`07/02`) & Tinh Anh (`07/03`):** Giải rõ “Mười Boss” tính trận kép trên đỉnh Tháp (`Marek → Cassian`) là 1 cuộc quyết chiến; tách rõ `14` sinh vật biến dị + `2` cấu tạo cổ trong 16 Tinh Anh. Đồng bộ `pois_exploration.json`: `boss_to_dai_bang` chuyển sang nhóm `scenic_quest` (Tinh Anh #4), để `wild_boss` còn đúng **4 Boss Hoang**.
9. **Cơ chế kết cục `Tái Khung` & `Giải Khung`:** Bổ sung rõ việc neo Đảo Trời thấp làm lò cấp lực vòng trong (`Tái Khung`) và nút đệm giữ di tích Đảo Trời không rơi (`Giải Khung`).
10. **Cơ chế *Mòn Dư Âm* của Garrick & Bà Maren:** Khớp liều sốc lạnh `×3` gây lỗ hổng ký ức cục bộ quanh `380 ĐT` và triệu chứng nhẹ 2 ngày của Bà Maren.

### B. Nhân vật, Vật chứng & Liên kết nhiệm vụ
1. **Brynjar (`07/02`, `05/05`, `04/04`, `12/00`):** Sửa từ *xích hai tay* thành **xích cổ chân** (giữ hai tay tự do rung chuông/vung búa); sửa động cơ `392 ĐT` (không còn nói sớm về `395 ĐT`); chỉnh quan hệ với Cassian từ *"bạn học thời trẻ"* thành *"đàn anh"*.
2. **Thứ bậc họ hàng Thorm – Oren (`05/01`, `05/05`, `06/03`, `12/00`):** Thorm (`240 ĐT`) lớn hơn Oren (`266 ĐT`) 26 năm → sửa toàn bộ thành **Thorm là anh họ Lão Oren** (Oren là em họ Thorm).
3. **Thống nhất giới tính Nori (`04/04`, `02/05`, `10/02`, `12/00`):** Khóa thống nhất **cô bé Nori (13 tuổi)**.
4. **Hald — thư cuối & từ ngữ (`09/02`, `05/05`):** Thống nhất lời dặn không tự leo đèn số 3 lúc bão khớp Codex `[26]`; đổi *"chân vịt"* → *"trục bánh lái"*; đổi *"áo phao / hộp thiếc"* → *"áo da nổi / hộp đồng"*.
5. **Giếng Sâu số 4 (`08/01`):** Đổi dấu song sắt khóa ngoài nhốt thợ mỏ từ *Phường Không Dấu* → **Xưởng Đúc Hoàng Gia** đúc vội bằng gang rẻ sau `380 ĐT`.
6. **Phân tách `Sổ Thảo Dược` & `Sổ Tiếp Nhận Trẻ Lạc 384` (`09/01`, `10/01`):** Bản gốc *Sổ Thảo Dược* nằm ở `xom_hoang` (`so_thuoc`); bản chính *Sổ Tiếp Nhận Trẻ Lạc 384* (`[18]`) nằm ở `cong_co` (`phong_elena`). Sửa Codex `[17]`.
7. **Hũ gốm *Hang Ngọc* (`02/03`, `08/01`):** Ghi rõ là hũ gốm lập từ `368 ĐT` được Cassian bổ sung thêm ghi chép tới `395 ĐT`, khớp lý do Mirella niêm hũ.
8. **Chìa số 2 của Harek (`01/03`):** Đồng bộ về **ruột cần câu tre mục**.
9. **Thalarin (`02/02`, `03/05`, `04/03`, `09/01`, `10/02`, `12/00`):** Khóa chỗ ẩn hiện tại ở **`phong_trang` (Rừng Phong Lâm)**, dời sang từ rìa **Rừng Gãy** góc Đông Nam sau thời trẻ.
10. **Cân chỉnh `am_gio`, Lòng Trung Thành #3/#5/#6, tên cổ vật #2/#15/#17/#20, `Sổ Nhà Ngủ Đêm Đông` (`10/01:147`), `05/02` (xóa 2 dòng trùng Marek & đánh số Mirella 1–4), ghi chú nháp trong `12/00`, `Bà Kinu` ở Trà Mây, `Halvor` (~345 ĐT), `Đền Chìm / Lệnh Cấm Đáy Hồ`, từ hiện đại (*buff*, *nổ mìn*).**

### C. Đồng Bộ Phương Hướng Theo Bản Đồ Xoay Mới Của Mod (`tools/world/regions.py` + `orient.py`)
- Cập nhật đồng bộ toàn bộ phương hướng trong `12/00`, `01/02`, `02/00–05`, `03/01–05`, `04/02`, `05/01`, `06/01–02`, `08/01`, `09/01–02`, `10/01` theo chuẩn: **Aurelia = Nam, Kazenori = Đông, Qasir = Tây, Skjold = Bắc** (Solbrook→Đồng Vàng: Tây Bắc; Solbrook→Bến Liễu: Tây; Bến Liễu→Phong Lâm: Tây Nam; Trà Mây→Đèn Giấy: Tây Bắc; Chài Sương→Torii: Tây Nam; Đèn Giấy→Torii: Nam; Du Mục→Chà Là: Tây Bắc; Du Mục→Chợ Vòm: Bắc; Chợ Vòm→Hổ Phách: Đông; Thông→Suối Nóng: Nam; Thông→Hải Đăng: Đông; Suối Nóng→Lò Sưởi: Đông Nam; tách rõ Đảo Đèn Tắt ngoài khơi Đông Nam và Đảo Bia Bão ngoài khơi Đông Bắc).

## 2. Kết Quả Kiểm Tra Tự Động Sau Sửa
- `0` tọa độ cứng `(x, y, z)` lọt vào văn bản `.md`.
- `0` liên kết gãy trong `00_INDEX.md`.
- `0` dòng trùng lặp nguyên văn dài (>= 55 ký tự) giữa hai file `.md` khác nhau.
- `16/16` khu dân cư và `48/48` điểm khám phá hợp lệ trên đất liền (`Sea hits: []`, `4` Boss Hoang, `9` Hầm ngục, `18` Ngắm cảnh, `17` Phong cảnh/Side Quest).
- `vaeloria_interactive_map.html`: JSON & JS sạch lỗi (`node --check` exit `0`), chạy offline hoàn toàn với 3 lớp bản đồ.
