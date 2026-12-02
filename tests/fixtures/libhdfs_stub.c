/*
 * Minimal libhdfs stand-in used by tests/runtime_*.rs.
 *
 * It exports the functions declared by the latest vendored hdfs.h so the
 * runtime loader has a complete ABI to resolve without Hadoop or a JVM. The
 * implementations only return benign sentinels; the few functions exercised by
 * the tests have deterministic behavior.
 *
 * Build with -DOMIT_HDFS_GET_CAPACITY to test missing-symbol reporting.
 */

#include <stdint.h>
#include <string.h>

#include <hdfs/hdfs.h>

static hdfsFS sentinel_fs(void) {
    return (hdfsFS)(uintptr_t)0x1;
}

static hdfsFile sentinel_file(void) {
    return (hdfsFile)(uintptr_t)0x2;
}

int hdfsFileIsOpenForRead(hdfsFile file) {
    (void)file;
    return 1;
}

int hdfsFileIsOpenForWrite(hdfsFile file) {
    (void)file;
    return 0;
}

int hdfsFileGetReadStatistics(hdfsFile file, struct hdfsReadStatistics **stats) {
    (void)file;
    (void)stats;
    return 0;
}

int64_t hdfsReadStatisticsGetRemoteBytesRead(const struct hdfsReadStatistics *stats) {
    (void)stats;
    return 0;
}

void hdfsFileFreeReadStatistics(struct hdfsReadStatistics *stats) {
    (void)stats;
}

hdfsFS hdfsConnectAsUser(const char *nn, tPort port, const char *user) {
    (void)nn;
    (void)port;
    (void)user;
    return sentinel_fs();
}

hdfsFS hdfsConnect(const char *nn, tPort port) {
    (void)nn;
    (void)port;
    return sentinel_fs();
}

hdfsFS hdfsConnectAsUserNewInstance(const char *nn, tPort port, const char *user) {
    (void)nn;
    (void)port;
    (void)user;
    return sentinel_fs();
}

hdfsFS hdfsConnectNewInstance(const char *nn, tPort port) {
    (void)nn;
    (void)port;
    return sentinel_fs();
}

hdfsFS hdfsBuilderConnect(struct hdfsBuilder *bld) {
    (void)bld;
    return sentinel_fs();
}

struct hdfsBuilder *hdfsNewBuilder(void) {
    return (struct hdfsBuilder *)(uintptr_t)0x3;
}

void hdfsBuilderSetForceNewInstance(struct hdfsBuilder *bld) {
    (void)bld;
}

void hdfsBuilderSetNameNode(struct hdfsBuilder *bld, const char *nn) {
    (void)bld;
    (void)nn;
}

void hdfsBuilderSetNameNodePort(struct hdfsBuilder *bld, tPort port) {
    (void)bld;
    (void)port;
}

void hdfsBuilderSetUserName(struct hdfsBuilder *bld, const char *userName) {
    (void)bld;
    (void)userName;
}

void hdfsBuilderSetKerbTicketCachePath(struct hdfsBuilder *bld,
                                       const char *kerbTicketCachePath) {
    (void)bld;
    (void)kerbTicketCachePath;
}

void hdfsFreeBuilder(struct hdfsBuilder *bld) {
    (void)bld;
}

int hdfsBuilderConfSetStr(struct hdfsBuilder *bld, const char *key, const char *val) {
    (void)bld;
    (void)key;
    (void)val;
    return 0;
}

int hdfsConfGetStr(const char *key, char **val) {
    (void)key;
    (void)val;
    return 0;
}

int hdfsConfGetInt(const char *key, int32_t *val) {
    (void)key;
    (void)val;
    return 0;
}

void hdfsConfStrFree(char *val) {
    (void)val;
}

int hdfsDisconnect(hdfsFS fs) {
    (void)fs;
    return 0;
}

hdfsFile hdfsOpenFile(hdfsFS fs, const char *path, int flags, int bufferSize,
                      short replication, tSize blocksize) {
    (void)fs;
    (void)path;
    (void)flags;
    (void)bufferSize;
    (void)replication;
    (void)blocksize;
    return sentinel_file();
}

int hdfsCloseFile(hdfsFS fs, hdfsFile file) {
    (void)fs;
    (void)file;
    return 0;
}

int hdfsExists(hdfsFS fs, const char *path) {
    (void)fs;
    (void)path;
    return 0;
}

int hdfsSeek(hdfsFS fs, hdfsFile file, tOffset desiredPos) {
    (void)fs;
    (void)file;
    (void)desiredPos;
    return 0;
}

tOffset hdfsTell(hdfsFS fs, hdfsFile file) {
    (void)fs;
    (void)file;
    return 0;
}

tSize hdfsRead(hdfsFS fs, hdfsFile file, void *buffer, tSize length) {
    static const char payload[] = "hello";
    (void)fs;
    (void)file;
    if (length < (tSize)sizeof(payload)) {
        return -1;
    }
    memcpy(buffer, payload, sizeof(payload));
    return (tSize)sizeof(payload);
}

tSize hdfsPread(hdfsFS fs, hdfsFile file, tOffset position, void *buffer, tSize length) {
    (void)fs;
    (void)file;
    (void)position;
    (void)buffer;
    (void)length;
    return 0;
}

tSize hdfsWrite(hdfsFS fs, hdfsFile file, const void *buffer, tSize length) {
    (void)fs;
    (void)file;
    (void)buffer;
    (void)length;
    return 0;
}

int hdfsFlush(hdfsFS fs, hdfsFile file) {
    (void)fs;
    (void)file;
    return 0;
}

int hdfsHFlush(hdfsFS fs, hdfsFile file) {
    (void)fs;
    (void)file;
    return 0;
}

int hdfsHSync(hdfsFS fs, hdfsFile file) {
    (void)fs;
    (void)file;
    return 0;
}

int hdfsAvailable(hdfsFS fs, hdfsFile file) {
    (void)fs;
    (void)file;
    return 0;
}

int hdfsCopy(hdfsFS srcFS, const char *src, hdfsFS dstFS, const char *dst) {
    (void)srcFS;
    (void)src;
    (void)dstFS;
    (void)dst;
    return 0;
}

int hdfsMove(hdfsFS srcFS, const char *src, hdfsFS dstFS, const char *dst) {
    (void)srcFS;
    (void)src;
    (void)dstFS;
    (void)dst;
    return 0;
}

int hdfsDelete(hdfsFS fs, const char *path, int recursive) {
    (void)fs;
    (void)path;
    (void)recursive;
    return 0;
}

int hdfsRename(hdfsFS fs, const char *oldPath, const char *newPath) {
    (void)fs;
    (void)oldPath;
    (void)newPath;
    return 0;
}

char *hdfsGetWorkingDirectory(hdfsFS fs, char *buffer, size_t bufferSize) {
    (void)fs;
    (void)buffer;
    (void)bufferSize;
    return NULL;
}

int hdfsSetWorkingDirectory(hdfsFS fs, const char *path) {
    (void)fs;
    (void)path;
    return 0;
}

int hdfsCreateDirectory(hdfsFS fs, const char *path) {
    (void)fs;
    (void)path;
    return 0;
}

int hdfsSetReplication(hdfsFS fs, const char *path, int16_t replication) {
    (void)fs;
    (void)path;
    (void)replication;
    return 0;
}

hdfsFileInfo *hdfsListDirectory(hdfsFS fs, const char *path, int *numEntries) {
    (void)fs;
    (void)path;
    (void)numEntries;
    return NULL;
}

hdfsFileInfo *hdfsGetPathInfo(hdfsFS fs, const char *path) {
    (void)fs;
    (void)path;
    return NULL;
}

void hdfsFreeFileInfo(hdfsFileInfo *hdfsFileInfo, int numEntries) {
    (void)hdfsFileInfo;
    (void)numEntries;
}

char ***hdfsGetHosts(hdfsFS fs, const char *path, tOffset start, tOffset length) {
    (void)fs;
    (void)path;
    (void)start;
    (void)length;
    return NULL;
}

void hdfsFreeHosts(char ***blockHosts) {
    (void)blockHosts;
}

tOffset hdfsGetDefaultBlockSize(hdfsFS fs) {
    (void)fs;
    return 128 * 1024 * 1024;
}

tOffset hdfsGetDefaultBlockSizeAtPath(hdfsFS fs, const char *path) {
    (void)fs;
    (void)path;
    return 128 * 1024 * 1024;
}

#ifndef OMIT_HDFS_GET_CAPACITY
tOffset hdfsGetCapacity(hdfsFS fs) {
    (void)fs;
    return 0;
}
#endif

tOffset hdfsGetUsed(hdfsFS fs) {
    (void)fs;
    return 0;
}

int hdfsChown(hdfsFS fs, const char *path, const char *owner, const char *group) {
    (void)fs;
    (void)path;
    (void)owner;
    (void)group;
    return 0;
}

int hdfsChmod(hdfsFS fs, const char *path, short mode) {
    (void)fs;
    (void)path;
    (void)mode;
    return 0;
}

int hdfsUtime(hdfsFS fs, const char *path, tTime mtime, tTime atime) {
    (void)fs;
    (void)path;
    (void)mtime;
    (void)atime;
    return 0;
}

struct hadoopRzOptions *hadoopRzOptionsAlloc(void) {
    return (struct hadoopRzOptions *)(uintptr_t)0x4;
}

int hadoopRzOptionsSetSkipChecksum(struct hadoopRzOptions *opts, int skip) {
    (void)opts;
    (void)skip;
    return 0;
}

int hadoopRzOptionsSetByteBufferPool(struct hadoopRzOptions *opts, const char *className) {
    (void)opts;
    (void)className;
    return 0;
}

void hadoopRzOptionsFree(struct hadoopRzOptions *opts) {
    (void)opts;
}

struct hadoopRzBuffer *hadoopReadZero(hdfsFile file, struct hadoopRzOptions *opts,
                                      int32_t maxLength) {
    (void)file;
    (void)opts;
    (void)maxLength;
    return NULL;
}

int32_t hadoopRzBufferLength(const struct hadoopRzBuffer *buffer) {
    (void)buffer;
    return 0;
}

const void *hadoopRzBufferGet(const struct hadoopRzBuffer *buffer) {
    (void)buffer;
    return NULL;
}

void hadoopRzBufferFree(hdfsFile file, struct hadoopRzBuffer *buffer) {
    (void)file;
    (void)buffer;
}

int hdfsFileIsEncrypted(hdfsFileInfo *hdfsFileInfo) {
    (void)hdfsFileInfo;
    return 0;
}

int hdfsFileClearReadStatistics(hdfsFile file) {
    (void)file;
    return 0;
}

int hdfsTruncateFile(hdfsFS fs, const char *path, tOffset newlength) {
    (void)fs;
    (void)path;
    (void)newlength;
    return 0;
}

int hdfsUnbufferFile(hdfsFile file) {
    (void)file;
    return 0;
}

struct hdfsStreamBuilder *hdfsStreamBuilderAlloc(hdfsFS fs, const char *path, int flags) {
    (void)fs;
    (void)path;
    (void)flags;
    return (struct hdfsStreamBuilder *)(uintptr_t)0x5;
}

void hdfsStreamBuilderFree(struct hdfsStreamBuilder *bld) {
    (void)bld;
}

int hdfsStreamBuilderSetBufferSize(struct hdfsStreamBuilder *bld, int32_t bufferSize) {
    (void)bld;
    (void)bufferSize;
    return 0;
}

int hdfsStreamBuilderSetReplication(struct hdfsStreamBuilder *bld, int16_t replication) {
    (void)bld;
    (void)replication;
    return 0;
}

int hdfsStreamBuilderSetDefaultBlockSize(struct hdfsStreamBuilder *bld,
                                         int64_t defaultBlockSize) {
    (void)bld;
    (void)defaultBlockSize;
    return 0;
}

hdfsFile hdfsStreamBuilderBuild(struct hdfsStreamBuilder *bld) {
    (void)bld;
    return sentinel_file();
}

int hdfsGetHedgedReadMetrics(hdfsFS fs, struct hdfsHedgedReadMetrics **metrics) {
    (void)fs;
    (void)metrics;
    return 0;
}

void hdfsFreeHedgedReadMetrics(struct hdfsHedgedReadMetrics *metrics) {
    (void)metrics;
}

char *hdfsGetLastExceptionRootCause(void) {
    return NULL;
}

char *hdfsGetLastExceptionStackTrace(void) {
    return NULL;
}

int hdfsPreadFully(hdfsFS fs, hdfsFile file, tOffset position, void *buffer, tSize length) {
    (void)fs;
    (void)file;
    (void)position;
    (void)buffer;
    (void)length;
    return 0;
}
