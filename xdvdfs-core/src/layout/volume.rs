use super::DirectoryEntryTable;
use super::DiskRegion;

pub const VOLUME_HEADER_MAGIC: [u8; 0x14] = *b"MICROSOFT*XBOX*MEDIA";

/// XDVDFS volume information, located at sector 32 on the disk
#[repr(C)]
#[repr(packed)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct VolumeDescriptor {
    magic0: [u8; 0x14],
    pub root_table: DirectoryEntryTable,
    pub filetime: u64,
    unused: [u8; 0x7c8],
    magic1: [u8; 0x14],
}

impl VolumeDescriptor {
    pub fn new(root_table: DirectoryEntryTable) -> Self {
        Self {
            magic0: VOLUME_HEADER_MAGIC,
            root_table,
            filetime: 0,
            unused: [0; 0x7c8],
            magic1: VOLUME_HEADER_MAGIC,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.magic0 == VOLUME_HEADER_MAGIC && self.magic1 == VOLUME_HEADER_MAGIC
    }

    pub fn serialize(&self) -> alloc::vec::Vec<u8> {
        let mut buf = alloc::vec![0u8; 0x800];
        buf[0x00..0x14].copy_from_slice(&self.magic0);
        buf[0x14..0x18].copy_from_slice(&self.root_table.region.sector.to_le_bytes());
        buf[0x18..0x1c].copy_from_slice(&self.root_table.region.size.to_le_bytes());
        buf[0x1c..0x24].copy_from_slice(&self.filetime.to_le_bytes());
        buf[0x24..0x7ec].copy_from_slice(&self.unused);
        buf[0x7ec..0x800].copy_from_slice(&self.magic1);
        buf
    }

    pub fn deserialize(buf: &[u8; 0x800]) -> Self {
        let mut magic0 = [0u8; 0x14];
        magic0.copy_from_slice(&buf[0x00..0x14]);

        let sector = u32::from_le_bytes(buf[0x14..0x18].try_into().unwrap());
        let size = u32::from_le_bytes(buf[0x18..0x1c].try_into().unwrap());
        let root_table = DirectoryEntryTable {
            region: DiskRegion { sector, size },
        };

        let filetime = u64::from_le_bytes(buf[0x1c..0x24].try_into().unwrap());

        let mut unused = [0u8; 0x7c8];
        unused.copy_from_slice(&buf[0x24..0x7ec]);

        let mut magic1 = [0u8; 0x14];
        magic1.copy_from_slice(&buf[0x7ec..0x800]);

        Self {
            magic0,
            root_table,
            filetime,
            unused,
            magic1,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::layout::{DirectoryEntryTable, DiskRegion, VOLUME_HEADER_MAGIC};

    use super::VolumeDescriptor;

    #[test]
    fn test_layout_volume_create() {
        let root_table = DirectoryEntryTable {
            region: DiskRegion { size: 0, sector: 0 },
        };

        let volume = VolumeDescriptor::new(root_table);
        assert!(volume.is_valid());
    }

    #[test]
    fn test_layout_volume_invalid_magic0() {
        let root_table = DirectoryEntryTable {
            region: DiskRegion { size: 0, sector: 0 },
        };

        let mut volume = VolumeDescriptor::new(root_table);
        volume.magic0[0] = 1;
        assert!(!volume.is_valid());
    }

    #[test]
    fn test_layout_volume_invalid_magic1() {
        let root_table = DirectoryEntryTable {
            region: DiskRegion { size: 0, sector: 0 },
        };

        let mut volume = VolumeDescriptor::new(root_table);
        volume.magic1[0] = 1;
        assert!(!volume.is_valid());
    }

    #[test]
    fn test_layout_volume_serialize() {
        let root_table = DirectoryEntryTable {
            region: DiskRegion {
                size: 10,
                sector: 20,
            },
        };

        let volume = VolumeDescriptor::new(root_table);
        assert!(volume.is_valid());

        let serialized = volume.serialize();
        assert_eq!(serialized.len(), 0x800);
        assert_eq!(serialized[0..0x14], VOLUME_HEADER_MAGIC);
        assert_eq!(
            u32::from_le_bytes(serialized[0x14..0x18].try_into().unwrap()),
            20
        );
        assert_eq!(
            u32::from_le_bytes(serialized[0x18..0x1C].try_into().unwrap()),
            10
        );
        assert_eq!(serialized[0x7ec..0x800], VOLUME_HEADER_MAGIC);
    }

    #[test]
    fn test_layout_volume_deserialize() {
        let mut volume = [0u8; 0x800];
        volume[0..0x14].copy_from_slice(&VOLUME_HEADER_MAGIC);
        volume[0x7ec..0x800].copy_from_slice(&VOLUME_HEADER_MAGIC);
        volume[0x14] = 10;
        volume[0x18] = 20;

        let volume = VolumeDescriptor::deserialize(&volume);
        assert!(volume.is_valid());
        assert_eq!({ volume.root_table.region.sector }, 10);
        assert_eq!({ volume.root_table.region.size }, 20);
    }

    #[test]
    fn test_layout_volume_roundtrip_multibyte() {
        let root_table = DirectoryEntryTable {
            region: DiskRegion {
                sector: 0x11223344,
                size: 0x55667788,
            },
        };

        let mut volume = VolumeDescriptor::new(root_table);
        volume.filetime = 0x0102030405060708;
        volume.unused.fill(0xa5);

        let serialized = volume.serialize();
        assert_eq!(serialized.len(), 0x800);
        assert_eq!(&serialized[0x00..0x14], &VOLUME_HEADER_MAGIC);
        assert_eq!(&serialized[0x14..0x18], &[0x44, 0x33, 0x22, 0x11]);
        assert_eq!(&serialized[0x18..0x1c], &[0x88, 0x77, 0x66, 0x55]);
        assert_eq!(
            &serialized[0x1c..0x24],
            &[0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01]
        );
        assert!(serialized[0x24..0x7ec].iter().all(|&b| b == 0xa5));
        assert_eq!(&serialized[0x7ec..0x800], &VOLUME_HEADER_MAGIC);

        let buf: &[u8; 0x800] = serialized.as_slice().try_into().unwrap();
        let deserialized = VolumeDescriptor::deserialize(buf);
        assert_eq!(deserialized, volume);
    }
}
