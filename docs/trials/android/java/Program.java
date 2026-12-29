package lidra;
final class Program { static { System.loadLibrary("lidra"); } static native void start(Main to, String folder); static native void tell(byte[] words); }
