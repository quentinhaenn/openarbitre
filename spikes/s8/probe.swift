// Throwaway S8 probe. put: item whose ACL trusts only this binary. get: read it, print length only.
import Foundation
import Security
let svc = "openarbitre-s8-probe", acct = "dummy"
let q: [String: Any] = [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: svc, kSecAttrAccount as String: acct]
switch CommandLine.arguments.dropFirst().first ?? "" {
case "put":
    var me: SecTrustedApplication?
    SecTrustedApplicationCreateFromPath(nil, &me) // nil = this process
    var acc: SecAccess?
    SecAccessCreate(svc as CFString, [me!] as CFArray, &acc)
    var a = q; a[kSecValueData as String] = Data("dummy-secret-value".utf8); a[kSecAttrAccess as String] = acc!
    print("put", SecItemAdd(a as CFDictionary, nil))
case "get":
    var g = q; g[kSecReturnData as String] = true
    var out: CFTypeRef?
    let st = SecItemCopyMatching(g as CFDictionary, &out)
    print("get status", st, "len", (out as? Data)?.count ?? -1)
case "del":
    print("del", SecItemDelete(q as CFDictionary))
default: print("usage")
}
