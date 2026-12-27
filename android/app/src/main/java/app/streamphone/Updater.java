package app.streamphone;

import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInfo;
import android.content.pm.PackageInstaller;
import android.os.Build;
import android.widget.Toast;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.GeneralSecurityException;
import java.security.MessageDigest;

/**
 * Installs a newer version of the app over this one: downloads the APK, checks
 * it against the digest GitHub publishes for it, and hands it to Android.
 * Android itself accepts only an APK signed with the same key, and asks the
 * person to confirm where it wants to.
 */
final class Updater {

    /** Largest APK that is downloaded; the app has about 2 MB. */
    private static final long MAX_SIZE = 100L * 1024 * 1024;

    interface Progress {
        /** 0–100, or -1 when the size is not known. Returns false to stop. */
        boolean at(int percent);
    }

    /** The person closed the download. */
    static final class Stopped extends IOException {
    }

    private Updater() {
    }

    /** Downloads and checks the APK. Blocking. */
    static File download(Context context, String url, String sha256, Progress progress) throws IOException {
        File target = new File(context.getCacheDir(), "update.apk");
        HttpURLConnection http = (HttpURLConnection) new URL(url).openConnection();
        boolean good = false;
        try {
            http.setConnectTimeout(15000);
            http.setReadTimeout(30000);
            http.setRequestProperty("User-Agent", "StreamPhone-Android/" + BuildConfig.VERSION_NAME);
            if (http.getResponseCode() != 200) throw new IOException("status " + http.getResponseCode());
            long size = http.getContentLengthLong();
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            long done = 0;
            try (InputStream in = http.getInputStream(); OutputStream out = new FileOutputStream(target)) {
                byte[] chunk = new byte[32768];
                for (int n; (n = in.read(chunk)) > 0; ) {
                    done += n;
                    if (done > MAX_SIZE) throw new IOException("too large");
                    digest.update(chunk, 0, n);
                    out.write(chunk, 0, n);
                    if (!progress.at(size > 0 ? (int) Math.min(100, done * 100 / size) : -1)) throw new Stopped();
                }
            }
            if (!MainActivity.hex(digest.digest()).equalsIgnoreCase(sha256)) throw new IOException("the file does not match GitHub's digest");
            PackageInfo info = context.getPackageManager().getPackageArchiveInfo(target.getPath(), 0);
            if (info == null || !context.getPackageName().equals(info.packageName) || info.versionCode <= BuildConfig.VERSION_CODE) {
                throw new IOException("not a newer StreamPhone");
            }
            good = true;
            return target;
        } catch (GeneralSecurityException missing) {
            throw new IOException(missing);
        } finally {
            http.disconnect();
            if (!good) target.delete();
        }
    }

    /**
     * Hands the APK to Android. It answers through {@link Result}: with a
     * question for the person, or with how it ended. When it succeeds, this
     * process is ended by the system. Blocking.
     */
    static void install(Context context, File apk) throws IOException {
        PackageInstaller installer = context.getPackageManager().getPackageInstaller();
        PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        params.setAppPackageName(context.getPackageName());
        params.setSize(apk.length());
        // Android 12+: the person has already said yes in the app, so where
        // Android allows it, it does not ask once more.
        if (Build.VERSION.SDK_INT >= 31) params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED);
        int id = installer.createSession(params);
        boolean handed = false;
        try (PackageInstaller.Session session = installer.openSession(id)) {
            try (InputStream in = new FileInputStream(apk); OutputStream out = session.openWrite("StreamPhone", 0, apk.length())) {
                byte[] chunk = new byte[65536];
                for (int n; (n = in.read(chunk)) > 0; ) out.write(chunk, 0, n);
                session.fsync(out);
            }
            // The system fills in the answer, so the intent has to be mutable;
            // it names our own receiver, which nobody else can reach.
            Intent answer = new Intent(context, Result.class).setPackage(context.getPackageName());
            int flags = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
            session.commit(PendingIntent.getBroadcast(context, id, answer, flags).getIntentSender());
            handed = true;
        } finally {
            if (!handed) installer.abandonSession(id);
        }
    }

    /** Android's answer about the installation. Not exported: only the system's own reply gets here. */
    public static final class Result extends BroadcastReceiver {
        @Override
        @SuppressWarnings("deprecation")
        public void onReceive(Context context, Intent intent) {
            int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
            if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                Intent question = intent.getParcelableExtra(Intent.EXTRA_INTENT);
                if (question != null) context.startActivity(question.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
                return;
            }
            new File(context.getCacheDir(), "update.apk").delete();
            if (status == PackageInstaller.STATUS_SUCCESS || status == PackageInstaller.STATUS_FAILURE_ABORTED) return;
            android.util.Log.w("StreamPhone", "update: " + status + " " + intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE));
            Toast.makeText(context, R.string.update_failed, Toast.LENGTH_LONG).show();
        }
    }
}
