use crate::ffi;

macro_rules! native_string {
    ($(#[$attribute:meta])* $name:ident = $symbol:ident) => {
        $(#[$attribute])*
        pub static $name: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
            let symbol = concat!(stringify!($symbol), "\0");
            unsafe {
                $crate::private::take_string($crate::ffi::cd_coredata_copy_string_constant(
                    symbol.as_ptr().cast(),
                ))
            }
            .expect(concat!("Core Data did not return ", stringify!($symbol)))
        });
    };
}
pub(crate) use native_string;

/// Core Data items for context notification names.
pub mod context_notification_names {
    native_string!(
        /// Mirrors `NSManagedObjectContextWillSaveNotification`.
        WILL_SAVE = NSManagedObjectContextWillSaveNotification
    );
    native_string!(
        /// Mirrors `NSManagedObjectContextDidSaveNotification`.
        DID_SAVE = NSManagedObjectContextDidSaveNotification
    );
    native_string!(
        /// Mirrors `NSManagedObjectContextObjectsDidChangeNotification`.
        OBJECTS_DID_CHANGE = NSManagedObjectContextObjectsDidChangeNotification
    );
    native_string!(
        /// Mirrors `NSManagedObjectContextDidSaveObjectIDsNotification`.
        DID_SAVE_OBJECT_IDS = NSManagedObjectContextDidSaveObjectIDsNotification
    );
    native_string!(
        /// Mirrors the corresponding Core Data constant.
        DID_MERGE_CHANGES_OBJECT_IDS = NSManagedObjectContextDidMergeChangesObjectIDsNotification
    );
}

/// Core Data items for context user info keys.
pub mod context_user_info_keys {
    native_string!(
        /// Mirrors `NSInsertedObjectsKey`.
        INSERTED_OBJECTS = NSInsertedObjectsKey
    );
    native_string!(
        /// Mirrors `NSUpdatedObjectsKey`.
        UPDATED_OBJECTS = NSUpdatedObjectsKey
    );
    native_string!(
        /// Mirrors `NSDeletedObjectsKey`.
        DELETED_OBJECTS = NSDeletedObjectsKey
    );
    native_string!(
        /// Mirrors `NSRefreshedObjectsKey`.
        REFRESHED_OBJECTS = NSRefreshedObjectsKey
    );
    native_string!(
        /// Mirrors `NSInvalidatedObjectsKey`.
        INVALIDATED_OBJECTS = NSInvalidatedObjectsKey
    );
    native_string!(
        /// Mirrors `NSInvalidatedAllObjectsKey`.
        INVALIDATED_ALL_OBJECTS = NSInvalidatedAllObjectsKey
    );
    native_string!(
        /// Mirrors `NSInsertedObjectIDsKey`.
        INSERTED_OBJECT_IDS = NSInsertedObjectIDsKey
    );
    native_string!(
        /// Mirrors `NSUpdatedObjectIDsKey`.
        UPDATED_OBJECT_IDS = NSUpdatedObjectIDsKey
    );
    native_string!(
        /// Mirrors `NSDeletedObjectIDsKey`.
        DELETED_OBJECT_IDS = NSDeletedObjectIDsKey
    );
    native_string!(
        /// Mirrors `NSRefreshedObjectIDsKey`.
        REFRESHED_OBJECT_IDS = NSRefreshedObjectIDsKey
    );
    native_string!(
        /// Mirrors `NSInvalidatedObjectIDsKey`.
        INVALIDATED_OBJECT_IDS = NSInvalidatedObjectIDsKey
    );
    native_string!(
        /// Mirrors `NSManagedObjectContextQueryGenerationKey`.
        QUERY_GENERATION = NSManagedObjectContextQueryGenerationKey
    );
}

/// Core Data items for persistent store notification names.
pub mod persistent_store_notification_names {
    /// Mirrors `NSPersistentStoreCoordinatorStoresWillChangeNotification`.
    pub const STORES_WILL_CHANGE: &str = "NSPersistentStoreCoordinatorStoresWillChangeNotification";
    /// Mirrors `NSPersistentStoreCoordinatorStoresDidChangeNotification`.
    pub const STORES_DID_CHANGE: &str = "NSPersistentStoreCoordinatorStoresDidChangeNotification";
    /// Mirrors `NSPersistentStoreCoordinatorWillRemoveStoreNotification`.
    pub const WILL_REMOVE_STORE: &str = "NSPersistentStoreCoordinatorWillRemoveStoreNotification";
    /// Mirrors `NSPersistentStoreRemoteChangeNotification`.
    pub const REMOTE_CHANGE: &str = "NSPersistentStoreRemoteChangeNotification";
    /// Mirrors the corresponding Core Data constant.
    pub const CORE_SPOTLIGHT_INDEX_DID_UPDATE: &str =
        "NSCoreDataCoreSpotlightDelegateIndexDidUpdateNotification";
}

/// Core Data items for persistent store user info keys.
pub mod persistent_store_user_info_keys {
    native_string!(
        /// Mirrors `NSAddedPersistentStoresKey`.
        ADDED_PERSISTENT_STORES = NSAddedPersistentStoresKey
    );
    native_string!(
        /// Mirrors `NSRemovedPersistentStoresKey`.
        REMOVED_PERSISTENT_STORES = NSRemovedPersistentStoresKey
    );
    native_string!(
        /// Mirrors `NSUUIDChangedPersistentStoresKey`.
        UUID_CHANGED_PERSISTENT_STORES = NSUUIDChangedPersistentStoresKey
    );
    native_string!(
        /// Mirrors `NSPersistentStoreURLKey`.
        PERSISTENT_STORE_URL = NSPersistentStoreURLKey
    );
    native_string!(
        /// Mirrors `NSPersistentHistoryTokenKey`.
        PERSISTENT_HISTORY_TOKEN = NSPersistentHistoryTokenKey
    );
}

/// Core Data items for persistent store option keys.
pub mod persistent_store_option_keys {
    /// Mirrors `NSIgnorePersistentStoreVersioningOption`.
    pub const IGNORE_VERSIONING: &str = "NSIgnorePersistentStoreVersioningOption";
    /// Mirrors `NSSQLiteAnalyzeOption`.
    pub const SQLITE_ANALYZE: &str = "NSSQLiteAnalyzeOption";
    /// Mirrors `NSSQLiteManualVacuumOption`.
    pub const SQLITE_MANUAL_VACUUM: &str = "NSSQLiteManualVacuumOption";
    /// Mirrors `NSPersistentStoreForceDestroyOption`.
    pub const FORCE_DESTROY: &str = "NSPersistentStoreForceDestroyOption";
    /// Mirrors the corresponding Core Data constant.
    pub const DEFERRED_LIGHTWEIGHT_MIGRATION: &str =
        "NSPersistentStoreDeferredLightweightMigrationOptionKey";
    /// Mirrors `NSPersistentStoreStagedMigrationManagerOptionKey`.
    pub const STAGED_MIGRATION_MANAGER: &str = "NSPersistentStoreStagedMigrationManagerOptionKey";
    /// Mirrors `NSValidateXMLStoreOption`.
    pub const VALIDATE_XML_STORE: &str = "NSValidateXMLStoreOption";
    /// Mirrors `NSBinaryStoreSecureDecodingClasses`.
    pub const BINARY_STORE_SECURE_DECODING_CLASSES: &str = "NSBinaryStoreSecureDecodingClasses";
    /// Mirrors the corresponding Core Data constant.
    pub const BINARY_STORE_INSECURE_DECODING_COMPATIBILITY: &str =
        "NSBinaryStoreInsecureDecodingCompatibilityOption";
    /// Mirrors `NSCoreDataCoreSpotlightExporter`.
    pub const CORE_SPOTLIGHT_EXPORTER: &str = "NSCoreDataCoreSpotlightExporter";
}

/// Core Data items for persistent store metadata keys.
pub mod persistent_store_metadata_keys {
    native_string!(
        /// Mirrors `NSStoreTypeKey`.
        STORE_TYPE = NSStoreTypeKey
    );
    native_string!(
        /// Mirrors `NSStoreUUIDKey`.
        STORE_UUID = NSStoreUUIDKey
    );
    native_string!(
        /// Mirrors `NSStoreModelVersionHashesKey`.
        STORE_MODEL_VERSION_HASHES = NSStoreModelVersionHashesKey
    );
    native_string!(
        /// Mirrors `NSStoreModelVersionIdentifiersKey`.
        STORE_MODEL_VERSION_IDENTIFIERS = NSStoreModelVersionIdentifiersKey
    );
    native_string!(
        /// Mirrors `NSPersistentStoreOSCompatibility`.
        STORE_OS_COMPATIBILITY = NSPersistentStoreOSCompatibility
    );
    native_string!(
        /// Mirrors `NSPersistentStoreConnectionPoolMaxSizeKey`.
        STORE_CONNECTION_POOL_MAX_SIZE = NSPersistentStoreConnectionPoolMaxSizeKey
    );
    native_string!(
        /// Mirrors `NSPersistentStoreModelVersionChecksumKey`.
        STORE_MODEL_VERSION_CHECKSUM = NSPersistentStoreModelVersionChecksumKey
    );
}

/// Core Data items for error user info keys.
pub mod error_user_info_keys {
    native_string!(
        /// Mirrors `NSDetailedErrorsKey`.
        DETAILED_ERRORS = NSDetailedErrorsKey
    );
    native_string!(
        /// Mirrors `NSValidationObjectErrorKey`.
        VALIDATION_OBJECT = NSValidationObjectErrorKey
    );
    native_string!(
        /// Mirrors `NSValidationKeyErrorKey`.
        VALIDATION_KEY = NSValidationKeyErrorKey
    );
    native_string!(
        /// Mirrors `NSValidationPredicateErrorKey`.
        VALIDATION_PREDICATE = NSValidationPredicateErrorKey
    );
    native_string!(
        /// Mirrors `NSValidationValueErrorKey`.
        VALIDATION_VALUE = NSValidationValueErrorKey
    );
    native_string!(
        /// Mirrors `NSAffectedStoresErrorKey`.
        AFFECTED_STORES = NSAffectedStoresErrorKey
    );
    native_string!(
        /// Mirrors `NSAffectedObjectsErrorKey`.
        AFFECTED_OBJECTS = NSAffectedObjectsErrorKey
    );
    native_string!(
        /// Mirrors `NSPersistentStoreSaveConflictsErrorKey`.
        PERSISTENT_STORE_SAVE_CONFLICTS = NSPersistentStoreSaveConflictsErrorKey
    );
}

/// Core Data items for error domains.
pub mod error_domains {
    /// Mirrors `NSSQLiteErrorDomain`.
    pub const SQLITE: &str = "NSSQLiteErrorDomain";
}

/// Wraps `coredata_version_number(...)`.
pub fn coredata_version_number() -> f64 {
    unsafe { ffi::cd_coredata_version_number() }
}
