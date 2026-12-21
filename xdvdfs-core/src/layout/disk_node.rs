use super::DirectoryEntryDiskData;
use super::{DirentAttributes, DiskRegion};

/// On-disk representation of a directory entry tree node,
/// including the left and right children, and data.
///
/// Does not include the file name or padding.
#[repr(C)]
#[repr(packed)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct DirectoryEntryDiskNode {
    pub left_entry_offset: u16,
    pub right_entry_offset: u16,
    pub dirent: DirectoryEntryDiskData,
}

impl DirectoryEntryDiskNode {
    pub fn serialize(&self) -> [u8; 0xe] {
        let mut buffer = [0u8; 0xe];
        self.serialize_into(&mut buffer);
        buffer
    }

    pub fn serialize_into(&self, buf: &mut [u8]) {
        let buf = &mut buf[..0xe];
        buf[0..2].copy_from_slice(&self.left_entry_offset.to_le_bytes());
        buf[2..4].copy_from_slice(&self.right_entry_offset.to_le_bytes());
        buf[4..8].copy_from_slice(&self.dirent.data.sector.to_le_bytes());
        buf[8..12].copy_from_slice(&self.dirent.data.size.to_le_bytes());
        buf[12] = self.dirent.attributes.0;
        buf[13] = self.dirent.filename_length;
    }

    pub fn deserialize(buf: &[u8; 0xe]) -> Self {
        let left_entry_offset = u16::from_le_bytes(buf[0..2].try_into().unwrap());
        let right_entry_offset = u16::from_le_bytes(buf[2..4].try_into().unwrap());
        let sector = u32::from_le_bytes(buf[4..8].try_into().unwrap());
        let size = u32::from_le_bytes(buf[8..12].try_into().unwrap());
        let attributes = DirentAttributes(buf[12]);
        let filename_length = buf[13];

        Self {
            left_entry_offset,
            right_entry_offset,
            dirent: DirectoryEntryDiskData {
                data: DiskRegion { sector, size },
                attributes,
                filename_length,
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::layout::{DirectoryEntryDiskData, DirentAttributes, DiskRegion};

    use super::DirectoryEntryDiskNode;

    #[test]
    fn test_layout_dirent_disk_node_serialize() {
        let node = DirectoryEntryDiskNode {
            left_entry_offset: 257,
            right_entry_offset: 514,
            dirent: DirectoryEntryDiskData {
                data: DiskRegion { sector: 1, size: 2 },
                attributes: DirentAttributes(255),
                filename_length: 7,
            },
        };

        let serialized = node.serialize();
        assert_eq!(serialized[0..2], 257u16.to_le_bytes());
        assert_eq!(serialized[2..4], 514u16.to_le_bytes());
        assert_eq!(serialized[4..8], 1u32.to_le_bytes());
        assert_eq!(serialized[8..12], 2u32.to_le_bytes());
        assert_eq!(serialized[12], 255);
        assert_eq!(serialized[13], 7);
    }

    #[test]
    fn test_layout_dirent_disk_node_deserialize() {
        let serialized: [u8; 0xe] = [1, 1, 2, 2, 1, 0, 0, 0, 2, 0, 0, 0, 255, 7];

        let node = DirectoryEntryDiskNode::deserialize(&serialized);

        assert_eq!(
            node,
            DirectoryEntryDiskNode {
                left_entry_offset: 257,
                right_entry_offset: 514,
                dirent: DirectoryEntryDiskData {
                    data: DiskRegion { sector: 1, size: 2 },
                    attributes: DirentAttributes(255),
                    filename_length: 7,
                },
            }
        );
    }

    #[test]
    fn test_layout_dirent_disk_node_roundtrip_multibyte() {
        let node = DirectoryEntryDiskNode {
            left_entry_offset: 0x1234,
            right_entry_offset: 0x5678,
            dirent: DirectoryEntryDiskData {
                data: DiskRegion {
                    sector: 0x11223344,
                    size: 0x55667788,
                },
                attributes: DirentAttributes(0xab),
                filename_length: 42,
            },
        };

        let serialized = node.serialize();
        assert_eq!(
            serialized,
            [0x34, 0x12, 0x78, 0x56, 0x44, 0x33, 0x22, 0x11, 0x88, 0x77, 0x66, 0x55, 0xab, 42]
        );
        assert_eq!(DirectoryEntryDiskNode::deserialize(&serialized), node);
    }
}
