@IsTest
private class RatesTest {
    // @mara verifies REQ-RATES
    @IsTest
    static void isCurrent() {
        System.assertEquals(1, Rates.current());
    }
}
