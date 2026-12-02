-- Kembalikan data bisnis ke kondisi awal demo (pesanan dan persetujuan buatan demo dihapus).
DELETE FROM orders WHERE id >= 'ORD-2026-00200';
DELETE FROM approvals;
SELECT setval('order_seq', 200, false);
SELECT setval('approval_seq', 1, false);
