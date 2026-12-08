import CoreData
import Foundation

private let coreDataStringConstants: [String: String] = [
    "NSManagedObjectContextWillSaveNotification": NSManagedObjectContext.willSaveObjectsNotification.rawValue,
    "NSManagedObjectContextDidSaveNotification": NSManagedObjectContext.didSaveObjectsNotification.rawValue,
    "NSManagedObjectContextObjectsDidChangeNotification": NSManagedObjectContext.didChangeObjectsNotification.rawValue,
    "NSManagedObjectContextDidSaveObjectIDsNotification": NSManagedObjectContext.didSaveObjectIDsNotification.rawValue,
    "NSManagedObjectContextDidMergeChangesObjectIDsNotification": NSManagedObjectContext.didMergeChangesObjectIDsNotification.rawValue,
    "NSInsertedObjectsKey": NSInsertedObjectsKey,
    "NSUpdatedObjectsKey": NSUpdatedObjectsKey,
    "NSDeletedObjectsKey": NSDeletedObjectsKey,
    "NSRefreshedObjectsKey": NSRefreshedObjectsKey,
    "NSInvalidatedObjectsKey": NSInvalidatedObjectsKey,
    "NSInvalidatedAllObjectsKey": NSInvalidatedAllObjectsKey,
    "NSInsertedObjectIDsKey": NSInsertedObjectIDsKey,
    "NSUpdatedObjectIDsKey": NSUpdatedObjectIDsKey,
    "NSDeletedObjectIDsKey": NSDeletedObjectIDsKey,
    "NSRefreshedObjectIDsKey": NSRefreshedObjectIDsKey,
    "NSInvalidatedObjectIDsKey": NSInvalidatedObjectIDsKey,
    "NSManagedObjectContextQueryGenerationKey": NSManagedObjectContextQueryGenerationKey,
    "NSAddedPersistentStoresKey": NSAddedPersistentStoresKey,
    "NSRemovedPersistentStoresKey": NSRemovedPersistentStoresKey,
    "NSUUIDChangedPersistentStoresKey": NSUUIDChangedPersistentStoresKey,
    "NSPersistentStoreURLKey": NSPersistentStoreURLKey,
    "NSPersistentHistoryTokenKey": NSPersistentHistoryTokenKey,
    "NSStoreTypeKey": NSStoreTypeKey,
    "NSStoreUUIDKey": NSStoreUUIDKey,
    "NSStoreModelVersionHashesKey": NSStoreModelVersionHashesKey,
    "NSStoreModelVersionIdentifiersKey": NSStoreModelVersionIdentifiersKey,
    "NSPersistentStoreOSCompatibility": NSPersistentStoreOSCompatibility,
    "NSPersistentStoreConnectionPoolMaxSizeKey": NSPersistentStoreConnectionPoolMaxSizeKey,
    "NSPersistentStoreModelVersionChecksumKey": {
        if #available(macOS 15.0, *) {
            return NSPersistentStoreModelVersionChecksumKey
        }
        return "NSStoreModelVersionChecksumKey"
    }(),
    "NSDetailedErrorsKey": NSDetailedErrorsKey,
    "NSValidationObjectErrorKey": NSValidationObjectErrorKey,
    "NSValidationKeyErrorKey": NSValidationKeyErrorKey,
    "NSValidationPredicateErrorKey": NSValidationPredicateErrorKey,
    "NSValidationValueErrorKey": NSValidationValueErrorKey,
    "NSAffectedStoresErrorKey": NSAffectedStoresErrorKey,
    "NSAffectedObjectsErrorKey": NSAffectedObjectsErrorKey,
    "NSPersistentStoreSaveConflictsErrorKey": NSPersistentStoreSaveConflictsErrorKey,
    "NSPersistentCloudKitContainerEventUserInfoKey": NSPersistentCloudKitContainer.eventNotificationUserInfoKey,
]

@_cdecl("cd_coredata_version_number")
public func cdCoreDataVersionNumber() -> Double {
    NSCoreDataVersionNumber
}

@_cdecl("cd_coredata_copy_string_constant")
public func cdCoreDataCopyStringConstant(_ symbol: UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>? {
    guard let symbol = cdOptionalString(symbol), let value = coreDataStringConstants[symbol] else { return nil }
    return cdCString(value)
}
