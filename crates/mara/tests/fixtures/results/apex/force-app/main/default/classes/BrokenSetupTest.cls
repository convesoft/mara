@IsTest
private class BrokenSetupTest {
    @TestSetup
    static void prepare() {
        insert new Account();
    }

    // @mara verifies REQ-SETUP
    @IsTest
    static void neverRuns() {
        System.assert(true);
    }
}
