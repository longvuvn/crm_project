-- 002 seed data

INSERT INTO users (name, email, password_hash, role) VALUES
('Nguyễn Văn An',  'an@axumcrm.vn',    '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$hash_an_demo',    'member'),
('Trần Thị Bích',  'bich@axumcrm.vn',  '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$hash_bich_demo',  'member'),
('Lê Minh Châu',   'chau@axumcrm.vn',  '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$hash_chau_demo',  'member'),
('Phạm Quốc Dũng', 'dung@axumcrm.vn',  '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$hash_dung_demo',  'member'),
('Võ Thu Hà',      'ha@axumcrm.vn',    '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$hash_ha_demo',    'member');

INSERT INTO leads (name, company, email, phone, source, stage, status) VALUES
('Hoàng Gia Bảo',   'Bảo Long Logistics', 'bao@baolong.vn',     '0901234567', 'Website',      'New',          'Active'),
('Đặng Thu Trang',  'Trang Fashion',      'trang@tfashion.vn',  '0912345678', 'Referral',     'Contacted',    'Active'),
('Bùi Thanh Sơn',   'Sơn Hà Steel',       'son@sonhasteel.vn',  '0923456789', 'Social Media', 'Qualified',    'Active'),
('Ngô Lan Anh',     'Lan Anh Spa',        'lananh@laspa.vn',    '0934567890', 'Cold Call',    'Unqualified',  'Inactive'),
('Phan Minh Tuấn',  'Tuấn Tech',          'tuan@tuantech.vn',   '0945678901', 'Email',        'New',          'Active');

INSERT INTO customers (name, company, email, phone, notes) VALUES
('Lý Hoàng Nam',    'Nam Phát Trading',   'nam@namphat.vn',     '0281234567', 'Khách VIP, thanh toán đúng hạn'),
('Mai Thị Hồng',    'Hồng Hạnh Foods',    'hong@honghanh.vn',   '0282345678', 'Thích liên hệ qua Zalo'),
('Đỗ Văn Khoa',     'Khoa Digital',       'khoa@khoadigital.vn','0283456789', 'Cần hóa đơn VAT'),
('Trương Bảo Ngọc', 'Ngọc Bích Jewelry',  'ngoc@ngocbich.vn',   '0284567890', ''),
('Cao Đức Thắng',   'Thắng Lợi Co.',      'thang@thangloi.vn',  '0285678901', 'Đã mua 3 lần trong năm nay');

INSERT INTO deals (name, customer_id, amount, stage, expected_close) VALUES
('Gói CRM Enterprise - Nam Phát',  1, 120000000, 'Negotiation', '2027-01-15'),
('Triển khai website - Hồng Hạnh', 2,  45000000, 'Proposal',    '2027-01-30'),
('Hợp đồng bảo trì - Khoa Digital',3,  18000000, 'Won',         '2026-12-10'),
('Tư vấn Marketing - Ngọc Bích',   4,  30000000, 'Qualified',   '2027-02-20'),
('Gói Starter - Thắng Lợi',        5,   9500000, 'Lost',        '2026-11-25');

INSERT INTO activities (title, related_to, activity_type, due_at, status, notes, created_by) VALUES
('Gọi giới thiệu sản phẩm',        'Hoàng Gia Bảo',        'Calls',    '2026-12-19 09:00+07', 'Pending',   'Gọi buổi sáng, hỏi nhu cầu quản lý đơn hàng', 1),
('Họp demo CRM',                   'Nam Phát Trading',     'Meetings', '2026-12-22 14:00+07', 'Pending',   'Chuẩn bị demo module báo cáo', 2),
('Gửi báo giá website',            'Hồng Hạnh Foods',      'Emails',   '2026-12-18 17:00+07', 'Completed', 'Đã gửi báo giá bản 2', 2),
('Làm hợp đồng bảo trì',           'Khoa Digital',         'Tasks',    '2026-12-10 12:00+07', 'Completed', 'Đã ký và lưu trữ', 3),
('Follow up sau họp',              'Ngọc Bích Jewelry',    'Calls',    '2026-12-23 10:30+07', 'Pending',   '', 4);

INSERT INTO reports (title, date_from, date_to, format, created_by) VALUES
('Báo cáo doanh thu tháng 11',     '2026-11-01', '2026-11-30', 'PDF', 1),
('Danh sách lead Q4',              '2026-10-01', '2026-12-31', 'CSV', 2),
('Hiệu suất nhân viên tháng 12',   '2026-12-01', '2026-12-31', 'PDF', 5),
('Pipeline deals năm 2026',        '2026-01-01', '2026-12-31', 'CSV', 1),
('Hoạt động khách hàng tuần 50',   '2026-12-07', '2026-12-13', 'PDF', 3);