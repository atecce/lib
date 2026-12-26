// pdftext.swift PDF: the document's text, page by page (PDFKit), to stdout.
import Foundation
import PDFKit
guard CommandLine.arguments.count > 1, let doc = PDFDocument(url: URL(fileURLWithPath: CommandLine.arguments[1])) else {
    FileHandle.standardError.write("usage: pdftext PDF\n".data(using: .utf8)!); exit(1)
}
for i in 0..<doc.pageCount {
    print("=== page \(i + 1)")
    print(doc.page(at: i)?.string ?? "")
}
